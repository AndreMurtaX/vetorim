use super::{Frame, Input, Point, Shape, Studio};
use PathPart::{Anchor, Incoming, Outgoing};
use vetorim_format::{Arrow, ClosedPath, Knot, PathPart};

pub(super) struct Edit {
    layer: usize,
    origin: Point,
    size: Point,
    path: ClosedPath,
    original: ClosedPath,
    index: usize,
    part: PathPart,
    drag: Option<(Point, Point)>,
}

impl Edit {
    fn grid(&self) -> Point {
        let knot = self.path.knots()[self.index];
        match self.part {
            Anchor => knot.anchor,
            Incoming => knot.incoming,
            Outgoing => knot.outgoing,
        }
    }
    fn screen(&self, i: usize, part: PathPart) -> Point {
        let [x, y] = self
            .path
            .local_point(i, part, self.size)
            .expect("valid knot");
        self.origin.offset(Point {
            x: x.round() as i32,
            y: y.round() as i32,
        })
    }
    fn select(&mut self, p: Point) -> Result<(), &'static str> {
        let mut best = None;
        let mut distance = 82.;
        let mut consider = |i, part| {
            let q = self.screen(i, part);
            let d = (f64::from(q.x) - f64::from(p.x)).powi(2)
                + (f64::from(q.y) - f64::from(p.y)).powi(2);
            if d < distance {
                best = Some((i, part));
                distance = d;
            }
        };
        consider(self.index, self.part);
        for i in 0..self.path.knots().len() {
            consider(i, Anchor);
        }
        for part in [Incoming, Outgoing] {
            consider(self.index, part);
        }
        (self.index, self.part) = best.ok_or("Click an anchor or a visible handle")?;
        self.drag = Some((p, self.grid()));
        Ok(())
    }
    fn move_part(&mut self, grid: Point, dx: i64, dy: i64) -> Result<(), &'static str> {
        let at = |v: i32, d: i64, size: i32| {
            let n = i64::from(v) + (d * 10000 + d.signum() * i64::from(size / 2)) / i64::from(size);
            if (0..=10000).contains(&n) {
                Ok(n as i32)
            } else {
                Err("Keep points inside the layer box")
            }
        };
        let point = Point {
            x: at(grid.x, dx, self.size.x)?,
            y: at(grid.y, dy, self.size.y)?,
        };
        self.path = self.path.edited(self.index, self.part, point)?;
        Ok(())
    }
    fn input(&mut self, input: Input) -> Result<(), &'static str> {
        if !matches!(input, Input::Drag(_)) {
            self.drag = None;
        }
        match input {
            Input::Down(p) => self.select(p)?,
            Input::Drag(p) => {
                if let Some((start, grid)) = self.drag {
                    self.move_part(
                        grid,
                        i64::from(p.x) - i64::from(start.x),
                        i64::from(p.y) - i64::from(start.y),
                    )?;
                }
            }
            Input::Up | Input::Key(16..=18) => {}
            Input::Key(9) | Input::ShiftKey(9) => {
                let n = self.path.knots().len();
                self.index = (self.index + if input == Input::Key(9) { 1 } else { n - 1 }) % n;
                self.part = Anchor;
            }
            Input::Key(k @ 49..=51) => self.part = [Anchor, Incoming, Outgoing][(k - 49) as usize],
            Input::Key(67) => {
                let mut knots = self.path.knots().to_vec();
                knots[self.index] = Knot::corner(knots[self.index].anchor);
                self.path = ClosedPath::new(knots)?;
                self.part = Anchor;
            }
            Input::Key(82) => self.path = self.original.clone(),
            Input::Arrow(direction) => {
                let (dx, dy) = match direction {
                    Arrow::Left => (-1, 0),
                    Arrow::Right => (1, 0),
                    Arrow::Up => (0, -1),
                    Arrow::Down => (0, 1),
                };
                self.move_part(self.grid(), dx, dy)?;
            }
            _ => return Err("Apply points with Enter or cancel with Esc first"),
        }
        Ok(())
    }
    pub(super) fn frame(&self, s: &Studio) -> Frame {
        let mut figures = s.engine.frame();
        figures[self.layer].shape = Shape::Path(self.path.clone());
        let n = self.path.knots().len();
        let mut guide: Vec<_> = (0..=n)
            .map(|j| self.screen((self.index + j) % n, Anchor))
            .collect();
        guide.extend([
            self.screen(self.index, Incoming),
            self.screen(self.index, Anchor),
            self.screen(self.index, Outgoing),
        ]);
        let status = if s.message.is_empty() {
            format!(
                "Point {}/{} {:?} | Tab next | 1 Anchor 2 In 3 Out | Drag or arrows | Enter apply Esc cancel",
                self.index + 1,
                n,
                self.part
            )
        } else {
            format!("{} | Enter apply, Esc cancel", s.message)
        };
        Frame {
            status,
            figures,
            background: s.engine.background,
            dirty: s.recovered || s.saved != s.source || self.original != self.path,
            selected: Some(self.layer),
            path: Some(guide),
            active_point: Some(self.screen(self.index, self.part)),
        }
    }
}

impl Studio {
    pub(super) fn vertex_input(&mut self, input: Input) -> Result<(), String> {
        let Some(edit) = &mut self.vertices else {
            if self.drag.is_some()
                || self.drag_start.is_some()
                || self.targeting
                || self.choosing_parent
                || self.choosing_action.is_some()
                || self.pending_stop.is_some()
            {
                return Err("Finish the current edit before editing points".into());
            }
            let layer = self.selected.ok_or("Select a path first")?;
            let object = &self.source.objects[layer];
            let Shape::Path(path) = &object.shape else {
                return Err("Select a path or press Z to draw one".into());
            };
            self.vertices = Some(Edit {
                layer,
                origin: self
                    .engine
                    .world_pos(layer)
                    .ok_or("Path position unavailable")?,
                size: object.size,
                path: path.clone(),
                original: path.clone(),
                index: 0,
                part: Anchor,
                drag: None,
            });
            self.message.clear();
            return Ok(());
        };
        match input {
            Input::Key(27) => {
                self.vertices = None;
                self.message.clear();
            }
            Input::Key(13 | 89) => {
                if edit.path != edit.original {
                    let i = edit.layer;
                    let mut next = self.source.clone();
                    next.objects[i].shape = Shape::Path(edit.path.clone());
                    self.commit_tree(next, i)?;
                }
                self.vertices = None;
                self.message.clear();
            }
            _ => {
                if input != Input::Up {
                    self.message.clear();
                }
                edit.input(input)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Input::{Down, Drag, Key, Redo, Undo, Up};
    use vetorim_format::Scene;
    fn p(x: i32, y: i32) -> Point {
        Point { x, y }
    }
    fn harbor() -> Studio {
        Studio::new(Scene::parse(include_bytes!("../../../examples/harbor.json")).unwrap()).unwrap()
    }
    #[test]
    fn adjust_existing_curve_and_reload() {
        let mut s = harbor()
            .with_controller(std::path::Path::new("../../examples/harbor.vts"))
            .unwrap();
        let original = s.source.clone();
        let start = super::super::menus::STUDIO
            .iter()
            .flat_map(|(_, items)| items.iter())
            .find(|(label, _)| label.starts_with("Edit path points"))
            .unwrap()
            .1;
        assert_eq!(start, Key(89));
        let f = s.update(&[Down(p(460, 260)), Up, start], 0);
        let i = s.selected.unwrap();
        assert_eq!(s.source.objects[i].id, "sail");
        assert_eq!(f.active_point, Some(p(400, 120)));
        assert!(!f.dirty);
        assert_eq!(super::super::menus::workspace(&s).mode, "Points");
        let f = s.update(&[Down(p(460, 140)), Drag(p(480, 160)), Up], 0);
        assert_eq!(f.active_point, Some(p(480, 160)));
        assert!(f.dirty && s.source == original && s.undo.is_empty());
        let Shape::Path(path) = &f.figures[i].shape else {
            panic!()
        };
        assert_eq!(path.knots()[0].incoming, p(6000, 2000));
        let f = s.update(&[Key(49), Input::Arrow(Arrow::Down)], 0);
        assert_eq!(f.active_point, Some(p(400, 121)));
        let f = s.update(&[Key(51), Down(p(400, 121)), Drag(p(410, 155)), Up], 0);
        assert_eq!(f.active_point, Some(p(410, 155)));
        let f = s.update(&[Key(13)], 0);
        assert!(f.path.is_none() && s.vertices.is_none() && f.dirty);
        assert_eq!(s.undo.len(), 1);
        let edited = s.source.clone();
        let Shape::Path(path) = &edited.objects[i].shape else {
            panic!()
        };
        assert_eq!(
            path.knots()[0],
            Knot {
                anchor: p(2000, 50),
                incoming: p(6000, 2050),
                outgoing: p(2500, 1750)
            }
        );
        let mut expected = original.clone();
        expected.objects[i].shape = edited.objects[i].shape.clone();
        assert!(expected == edited);
        let mut bytes = Vec::new();
        edited.write_to(&mut bytes).unwrap();
        let reopened = Scene::parse(&bytes).unwrap();
        assert!(reopened == expected);
        let mut loaded = Studio::new(reopened).unwrap();
        loaded.controller.clone_from(&s.controller);
        let play = loaded.update(&[Key(32), Down(p(460, 260)), Up], 0);
        assert!(loaded.preview && play.path.is_none());
        assert_eq!(loaded.engine.world_pos(i), Some(p(440, 120)));
        assert!(!s.update(&[Undo], 0).dirty);
        assert!(s.source == original);
        s.update(&[Redo], 0);
        assert!(s.source == edited);
    }
    #[test]
    fn nested_handles_and_rejection() {
        let mut drawing = harbor().source;
        let index = drawing.objects.len() - 1;
        drawing.objects[index].parent = Some("mast".into());
        drawing.objects[index].pos = p(-32, 25);
        let mut s = Studio::new(drawing).unwrap();
        s.selected = Some(index);
        let original = s.source.clone();
        let f = s.update(&[Key(89), Key(50)], 0);
        assert_eq!(f.active_point, Some(p(460, 140)));
        let f = s.update(&[Down(p(460, 140)), Drag(p(i32::MIN, i32::MAX)), Up], 0);
        assert!(f.status.contains("inside the layer box") && !f.dirty);
        assert!(
            s.recovery_warning("denied")
                .contains("inside the layer box")
        );
        s.update(&[Key(67), Key(9), Input::ShiftKey(9), Key(50)], 0);
        let f = s.update(&[Down(p(400, 120)), Drag(p(420, 128)), Up], 0);
        assert_eq!(f.active_point, Some(p(420, 128)));
        assert!(f.dirty);
        assert!(!s.update(&[Key(82)], 0).dirty);
        s.update(
            &[Key(67), Input::Open, Input::New, Key(83), Key(32), Key(27)],
            0,
        );
        assert!(s.source == original && !s.preview && s.undo.is_empty() && s.vertices.is_none());
        s.update(&[Key(89), Key(67), Key(89)], 0);
        assert_eq!(s.source.objects[index].parent.as_deref(), Some("mast"));
        assert_eq!(s.source.objects[index].pos, p(-32, 25));
        assert_eq!(s.engine.world_pos(index), Some(p(360, 120)));
        assert!(s.source != original);
        s.update(&[Undo], 0);
        assert!(s.source == original);
    }
}
