use super::{Frame, Input, Point, Shape, Studio};
use PathPart::{Anchor, Incoming, Outgoing};
use vetorim_format::{Arrow, ClosedPath, Knot, PathPart};

pub(super) struct Edit {
    layer: usize,
    matrix: vetorim_format::Affine,
    pub(super) target: bool,
    removing: bool,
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
        let [x, y] = self.matrix.map([x, y]);
        Point {
            x: x.round() as i32,
            y: y.round() as i32,
        }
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
        // Only the linear part affects a drag delta. Avoid subtracting rounded screen origins.
        let [a, b, c, d, _, _] = self.matrix.coefficients();
        let det = a * d - b * c;
        let (dx, dy) = (dx as f64, dy as f64);
        let at = |v: i32, delta: f64, size: i32| {
            let value = f64::from(v) + (delta * 10000. / f64::from(size)).round();
            if (0.0..=10000.).contains(&value) {
                Ok(value as i32)
            } else {
                Err("Keep points inside the layer box")
            }
        };
        let point = Point {
            x: at(grid.x, (d * dx - c * dy) / det, self.size.x)?,
            y: at(grid.y, (a * dy - b * dx) / det, self.size.y)?,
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
    pub(super) fn removal_hint(&self) -> Option<&'static str> {
        self.removing
            .then_some("Remove shape tween | Enter apply, R restore, Esc cancel")
    }
    pub(super) fn frame(&self, s: &Studio) -> Frame {
        let mut figures = s.engine.frame();
        if let Some(hint) = self.removal_hint() {
            return Frame {
                status: format!("{hint} | {}", s.message),
                figures,
                background: s.engine.background,
                dirty: true,
                selected: Some(self.layer),
                path: None,
                active_point: None,
            };
        }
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
                "{}Point {}/{} {:?} | Tab next | 1 Anchor 2 In 3 Out | Drag or arrows | Enter apply Esc cancel",
                if self.target { "Target " } else { "" },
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
    pub(super) fn target_point(
        &mut self,
        edit: Option<(&str, &str, &str, &str)>,
    ) -> Result<(), String> {
        let i = self.selected.ok_or("Select a path first")?;
        let mut next = self.source.clone();
        let Shape::Path(source) = &next.objects[i].shape else {
            return Err("Expected a path layer".into());
        };
        let source = source.clone();
        let track = next.objects[i]
            .motion
            .get_or_insert_with(super::stationary_motion);
        if let Some((index, part, x, y)) = edit {
            let index = index
                .parse::<usize>()
                .ok()
                .and_then(|n| n.checked_sub(1))
                .ok_or("Expected a one-based knot index")?;
            let part = match part {
                "anchor" => Anchor,
                "in" => Incoming,
                "out" => Outgoing,
                _ => return Err("Expected anchor, in or out".into()),
            };
            let grid = |v: &str| v.parse::<i32>().map_err(|_| "Expected a grid coordinate");
            let path = track.shape_target.as_ref().unwrap_or(&source);
            let changed = path.edited(
                index,
                part,
                Point {
                    x: grid(x)?,
                    y: grid(y)?,
                },
            )?;
            if changed == *path {
                return Ok(());
            }
            track.shape_target = Some(changed);
        } else if track.shape_target.take().is_none() {
            return Err("No shape target".into());
        }
        self.commit_tree(next, i)
    }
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
            let target = input == Input::ShiftKey(90);
            let object = &self.source.objects[layer];
            let Shape::Path(path) = &object.shape else {
                return Err("Select a path or press Z to draw one".into());
            };
            let path = if target {
                object
                    .motion
                    .as_ref()
                    .and_then(|m| m.shape_target.as_ref())
                    .unwrap_or(path)
            } else {
                path
            };
            self.vertices = Some(Edit {
                layer,
                target,
                removing: false,
                matrix: self
                    .engine
                    .world_matrix(layer)
                    .ok_or("Path transform unavailable")?,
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
            Input::Key(46) if edit.target => {
                if self.source.objects[edit.layer]
                    .motion
                    .as_ref()
                    .is_none_or(|m| m.shape_target.is_none())
                {
                    return Err("No saved target. Press Esc to cancel".into());
                }
                edit.removing = true;
                edit.drag = None;
                self.message.clear();
            }
            Input::Key(82) if edit.removing => {
                edit.removing = false;
                self.message.clear();
            }
            Input::Key(13 | 89) | Input::ShiftKey(90)
                if input == Input::Key(13)
                    || (edit.target && input == Input::ShiftKey(90))
                    || (!edit.target && input == Input::Key(89)) =>
            {
                if edit.path != edit.original || edit.removing {
                    let i = edit.layer;
                    let mut next = self.source.clone();
                    if edit.target {
                        let track = next.objects[i]
                            .motion
                            .get_or_insert_with(super::stationary_motion);
                        track.shape_target = (!edit.removing).then(|| edit.path.clone());
                    } else {
                        next.objects[i].shape = Shape::Path(edit.path.clone());
                    }
                    if let Some(text) = &self.controller {
                        Self::link_scene(&next, text)?;
                    }
                    self.commit_tree(next, i)?;
                }
                self.vertices = None;
                self.message.clear();
            }
            _ if edit.removing => {}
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
    fn swell() -> Scene {
        Scene::parse(include_bytes!("../../../examples/swell.json")).unwrap()
    }
    #[test]
    fn shape_target_edit_scaled_and_reload() {
        let mut s = Studio::new(swell())
            .unwrap()
            .with_controller(std::path::Path::new("../../examples/swell.vts"))
            .unwrap();
        let start = Input::ShiftKey(90);
        let f = s.update(&[Down(p(450, 200)), Up, start, Key(51)], 0);
        assert_eq!(f.active_point, Some(p(330, 450)));
        assert!(f.status.contains("Target") && !f.dirty);
        let f = s.update(&[Down(p(330, 450)), Drag(p(330, 306)), Up], 0);
        assert!(f.dirty && s.source == swell());
        assert_eq!(f.active_point, Some(p(330, 306)));
        s.update(&[Key(13), Key(46)], 0);
        let expected =
            crate::recipe::apply(swell(), "select-id water\nshape-point 1 out 3000 6000")
                .unwrap()
                .source;
        assert!(s.source == expected && s.undo.len() == 1 && s.controller.is_some());
        let mut bytes = vec![];
        s.source.write_to(&mut bytes).unwrap();
        assert!(Scene::parse(&bytes).unwrap() == expected);
        s.update(&[Undo], 0);
        assert!(s.source == swell());
        s.update(&[Redo, start, Key(46)], 0);
        let warning = s.recovery_warning("denied");
        assert!(warning.contains("Remove shape tween") && warning.contains("R restore"));
        let restored = s.update(&[Key(82)], 0);
        assert!(restored.status.contains("Target"));
        assert!(!s.recovery_warning("denied").contains("Remove shape tween"));
        s.update(&[Key(46), Key(27)], 0);
        assert!(s.vertices.is_none() && s.undo.len() == 1);
        assert!(s.source == expected);
        s.update(&[start, Key(46), Key(13)], 0);
        assert!(
            s.source.objects[2]
                .motion
                .as_ref()
                .unwrap()
                .shape_target
                .is_none()
        );
        assert!(s.source.objects[2].shape == swell().objects[2].shape);
        s.update(&[Undo, Key(89), Key(51)], 0);
        let f = s.update(&[], 0);
        assert_eq!(f.active_point, Some(p(330, 90)));
    }
    #[test]
    fn shape_target_rotated_mirrored_and_noop() {
        let mut scene = swell();
        scene.objects[1].pos = p(600, 90);
        scene.objects[1].angle = 90;
        scene.objects[1].scale_y_percent = -150;
        scene.objects[2].motion = None;
        let mut s = Studio::new(scene.clone()).unwrap();
        s.select_layer(2).unwrap();
        let start = Input::ShiftKey(90);
        s.update(&[start, Key(13)], 0);
        assert!(s.source == scene && s.undo.is_empty());
        let f = s.update(&[start, Key(51)], 0);
        assert_eq!(f.active_point, Some(p(600, 270)));
        let f = s.update(&[Down(p(600, 270)), Drag(p(i32::MAX, i32::MIN)), Up], 0);
        assert!(f.status.contains("inside the layer box") && !f.dirty);
        s.update(&[Down(p(600, 270)), Drag(p(636, 270)), Up, Key(13)], 0);
        let track = s.source.objects[2].motion.as_ref().unwrap();
        assert!(track.playing && track.period_ms == 2000);
        assert_eq!(
            track.shape_target.as_ref().unwrap().knots()[0].outgoing,
            p(3000, 1000)
        );
        assert!(s.source.objects[2].shape == scene.objects[2].shape);
    }
    #[test]
    fn shape_target_invalid_middle_and_failed_entry() {
        let mut scene = swell();
        let knots = [p(0, 0), p(10000, 0), p(10000, 10000), p(0, 10000)].map(Knot::corner);
        scene.objects[2].shape = Shape::Path(ClosedPath::new(knots.to_vec()).unwrap());
        scene.objects[2].motion = None;
        let mut s = Studio::new(scene.clone()).unwrap();
        let start = Input::ShiftKey(90);
        s.select_layer(2).unwrap();
        s.update(&[start], 0);
        let mut rotated = knots;
        rotated.rotate_left(2);
        s.vertices.as_mut().unwrap().path = ClosedPath::new(rotated.to_vec()).unwrap();
        let f = s.update(&[Key(13)], 0);
        assert!(
            f.status.contains("step 32")
                && s.vertices.is_some()
                && s.source == scene
                && s.undo.is_empty()
        );
        s.update(&[Key(27)], 0);
        s.update(&[Down(p(394, 40)), Drag(p(404, 40)), start, Up], 0);
        assert!(s.vertices.is_none() && s.drag_start.is_none());
        assert_eq!(s.source.objects[3].pos.x, 402);
        for command in [
            "shape-point 0 in 0 0",
            "shape-point 9 out 0 0",
            "shape-point 1 in 10001 1",
            "remove-shape-target",
        ] {
            assert!(
                crate::recipe::apply(scene.clone(), &format!("select-id water\n{command}"))
                    .is_err()
            );
        }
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
