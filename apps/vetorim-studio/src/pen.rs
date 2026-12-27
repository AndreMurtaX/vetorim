use super::{Frame, Input, Object, Point, Shape, Studio};
use vetorim_format::{Arrow, ClosedPath, Knot};
use vetorim_render::Figure;

#[derive(Default)]
pub(super) struct Pen {
    knots: Vec<Knot>,
    dragging: bool,
    preview: Option<(Point, Point, ClosedPath)>,
}

const HELP: &str =
    "Pen | Click corners, drag curves | Backspace removes | Enter closes | Esc cancels";

fn inside(p: Point) -> bool {
    (0..900).contains(&p.x) && (0..540).contains(&p.y)
}
impl Pen {
    fn geometry(&self) -> Result<(Point, Point, ClosedPath), &'static str> {
        if self.knots.len() < 3 {
            return Err("Add at least three anchors");
        }
        let mut min = self.knots[0].anchor;
        let mut max = min;
        for k in &self.knots {
            for p in [k.anchor, k.incoming, k.outgoing] {
                min.x = min.x.min(p.x);
                min.y = min.y.min(p.y);
                max.x = max.x.max(p.x);
                max.y = max.y.max(p.y);
            }
        }
        let size = Point {
            x: max.x - min.x,
            y: max.y - min.y,
        };
        if size.x == 0 || size.y == 0 {
            return Err("Draw a path with width and height");
        }
        let normalize = |p: Point| Point {
            x: ((p.x - min.x) * 10000 + size.x / 2) / size.x,
            y: ((p.y - min.y) * 10000 + size.y / 2) / size.y,
        };
        let knots = self
            .knots
            .iter()
            .map(|k| Knot {
                anchor: normalize(k.anchor),
                incoming: normalize(k.incoming),
                outgoing: normalize(k.outgoing),
            })
            .collect();
        Ok((min, size, ClosedPath::new(knots)?))
    }
    pub(super) fn frame(&self, studio: &Studio) -> Frame {
        let mut figures = studio.engine.frame();
        if let Some((pos, size, path)) = self.preview.clone() {
            figures.push(Figure {
                gradient: None,
                transform: None,
                pos,
                size,
                shape: Shape::Path(path),
                rgb: 0xff7966,
                alpha: 190,
            });
        }
        let mut guide = Vec::new();
        if let Some(first) = self.knots.first() {
            guide.push(first.anchor);
            guide.extend(self.knots.iter().map(|k| k.anchor));
            if let Some(last) = self.knots.last()
                && last.incoming != last.outgoing
            {
                guide.extend([last.outgoing, last.incoming]);
            }
        }
        Frame {
            figures,
            background: studio.engine.background,
            selected: None,
            dirty: studio.recovered || studio.saved != studio.source || !self.knots.is_empty(),
            active_point: self.knots.last().map(|k| k.anchor),
            path: Some(guide),
            status: format!(
                "{}  |  {}/32",
                if studio.message.is_empty() {
                    HELP
                } else {
                    &studio.message
                },
                self.knots.len()
            ),
        }
    }
    fn input(&mut self, input: Input) -> Result<bool, &'static str> {
        if !matches!(input, Input::Drag(_)) {
            self.dragging = false;
        }
        match input {
            Input::Down(p) if inside(p) => {
                if self.knots.len() >= 3 {
                    let start = self.knots[0].anchor;
                    if (p.x - start.x).pow(2) + (p.y - start.y).pow(2) <= 25 {
                        return Ok(true);
                    }
                }
                if self.knots.len() == ClosedPath::LIMIT {
                    return Err("32 anchors reached. Enter closes the path");
                }
                if self.knots.iter().any(|k| k.anchor == p) {
                    return Err("Choose a different anchor");
                }
                self.knots.push(Knot::corner(p));
                self.dragging = true;
            }
            Input::Drag(p) if self.dragging => {
                let k = self.knots.last_mut().expect("drag starts at an anchor");
                let a = k.anchor;
                let dx = p.x.clamp(0, 899) - a.x;
                let dy = p.y.clamp(0, 539) - a.y;
                k.outgoing = Point {
                    x: a.x + dx,
                    y: a.y + dy,
                };
                k.incoming = Point {
                    x: (a.x - dx).clamp(0, 899),
                    y: (a.y - dy).clamp(0, 539),
                };
            }
            Input::Undo | Input::Key(8) => {
                self.knots.pop();
            }
            Input::Key(67) => {
                if let Some(k) = self.knots.last_mut() {
                    *k = Knot::corner(k.anchor);
                }
            }
            Input::Key(13 | 90) => return Ok(true),
            Input::Arrow(_) | Input::Key(37..=40) => {
                let Some(k) = self.knots.last_mut() else {
                    return Err("Place an anchor first");
                };
                let (x, y) = match input {
                    Input::Key(37) | Input::Arrow(Arrow::Left) => (-1, 0),
                    Input::Key(38) | Input::Arrow(Arrow::Up) => (0, -1),
                    Input::Key(39) | Input::Arrow(Arrow::Right) => (1, 0),
                    _ => (0, 1),
                };
                let d = Point { x, y };
                let next = Knot {
                    anchor: k.anchor.offset(d),
                    incoming: k.incoming.offset(d),
                    outgoing: k.outgoing.offset(d),
                };
                if ![next.anchor, next.incoming, next.outgoing]
                    .into_iter()
                    .all(inside)
                {
                    return Err("Keep anchors and handles on stage");
                }
                *k = next;
            }
            Input::Drag(_) | Input::Up | Input::Key(16..=18) => {}
            _ => return Err("Finish the path with Enter or cancel with Esc first"),
        }
        Ok(false)
    }
}

impl Studio {
    pub(super) fn pen_input(&mut self, input: Input) -> Result<(), String> {
        let Some(pen) = &mut self.pen else {
            if self.source.objects.len() >= 512 {
                return Err("No free layer for a path".into());
            }
            if self.drag_start.is_some()
                || self.drag.is_some()
                || self.targeting
                || self.pending_stop.is_some()
                || self.choosing_action.is_some()
                || self.choosing_parent
            {
                return Err("Finish the current edit before using the pen".into());
            }
            self.message.clear();
            self.pen = Some(Pen::default());
            return Ok(());
        };
        if input == Input::Key(27) {
            self.pen = None;
            self.message.clear();
            return Ok(());
        }
        if !matches!(input, Input::Up | Input::Drag(_)) {
            self.message.clear();
        }
        if !pen.input(input)? {
            if !matches!(input, Input::Up | Input::Key(16..=18)) {
                pen.preview = pen.geometry().ok();
            }
            return Ok(());
        }
        let (pos, size, path) = pen.geometry()?;
        let mut scene = self.source.clone();
        let id = (1..)
            .map(|i| format!("path{i}"))
            .find(|id| !scene.objects.iter().any(|o| &o.id == id))
            .unwrap();
        let index = scene.objects.len();
        scene.objects.push(Object {
            video_frame_ms: None,
            pcm8: Vec::new(),
            angle: 0,
            scale_x_percent: 100,
            scale_y_percent: 100,
            opacity: 100,
            gradient: None,
            id,
            shape: Shape::Path(path),
            pos,
            size,
            color: "#FF7966".into(),
            parent: None,
            motion: None,
            on_click: None,
            key: None,
            code: None,
        });
        self.commit_tree(scene, index)?;
        self.pen = None;
        self.message = "Path added | C changes color | Ctrl+Z undoes".into();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Input::{Down, Drag, Key, Redo, Undo, Up};
    fn p(x: i32, y: i32) -> Point {
        Point { x, y }
    }
    fn blank() -> Studio {
        Studio::new(super::super::Scene::parse(super::super::EMPTY).unwrap()).unwrap()
    }

    #[test]
    fn pen_curve_transaction() {
        let mut s = blank();
        let start = super::super::menus::STUDIO
            .iter()
            .flat_map(|(_, items)| items.iter())
            .find(|(label, _)| label.starts_with("Pen tool"))
            .unwrap()
            .1;
        assert_eq!(start, Key(90));
        let open = s.update(
            &[
                start,
                Down(p(100, 100)),
                Up,
                Down(p(300, 100)),
                Drag(p(340, 160)),
                Up,
                Down(p(300, 300)),
                Up,
            ],
            0,
        );
        assert_eq!(super::super::menus::workspace(&s).mode, "Pen");
        assert!(open.dirty && open.figures.len() == 1 && open.path.is_some());
        assert_eq!(open.figures[0].alpha, 190);
        assert_eq!(open.active_point, Some(p(300, 300)));
        assert!(s.source.objects.is_empty() && s.undo.is_empty() && s.engine.frame().is_empty());
        s.update(&[Input::Open, Input::New, Key(83), Key(122), Key(32)], 0);
        assert!(s.pen.is_some() && !s.preview && s.source.objects.is_empty());
        let closed = s.update(&[Down(p(100, 300)), Up, Down(p(101, 100)), Up], 0);
        assert!(s.pen.is_none() && closed.dirty && closed.path.is_none());
        assert_eq!(closed.figures.len(), 1);
        assert_eq!(closed.figures[0].alpha, 255);
        assert_eq!(s.selected, Some(0));
        assert_eq!(s.undo.len(), 1);
        let obj = &s.source.objects[0];
        assert_eq!(obj.pos, p(100, 40));
        assert_eq!(obj.size, p(240, 260));
        let Shape::Path(path) = &obj.shape else {
            panic!()
        };
        assert_eq!(path.knots().len(), 4);
        assert_ne!(path.knots()[1].anchor, path.knots()[1].incoming);
        assert_ne!(path.knots()[1].anchor, path.knots()[1].outgoing);
        let mut bytes = Vec::new();
        s.source.write_to(&mut bytes).unwrap();
        let restored = super::super::Scene::parse(&bytes).unwrap();
        assert!(s.source == restored);
        assert_eq!(
            Studio::new(restored).unwrap().engine.pick(p(200, 200)),
            Some(0)
        );
        assert!(!s.update(&[Undo], 0).dirty);
        assert!(s.source.objects.is_empty());
        assert!(s.update(&[Redo], 0).dirty);
        let play = s.update(&[Key(32), Key(90)], 0);
        assert!(s.preview && s.pen.is_none() && play.path.is_none());
        assert_eq!(play.figures.len(), 1);
    }
    #[test]
    fn invalid_draft_keeps_old_scene_and_can_be_repaired() {
        let mut s = blank();
        s.update(&[Key(49)], 0);
        let previous = s.source.clone();
        let selected = s.selected;
        let frame = s.update(
            &[
                Key(90),
                Down(p(20, 20)),
                Down(p(120, 120)),
                Down(p(20, 120)),
                Down(p(120, 20)),
                Key(13),
            ],
            0,
        );
        assert!(frame.status.contains("crosses"));
        assert!(s.source == previous && s.selected == selected && s.undo.len() == 1);
        s.update(&[Key(8), Key(13)], 0);
        assert!(s.pen.is_none() && s.source.objects.len() == 2);
        s.update(
            &[
                Undo,
                Key(90),
                Down(p(20, 30)),
                Drag(p(-20, 60)),
                Up,
                Key(67),
                Key(39),
            ],
            0,
        );
        assert_eq!(s.pen.as_ref().unwrap().knots, [Knot::corner(p(21, 30))]);
        s.update(&[Undo, Key(27)], 0);
        assert!(
            s.pen.is_none() && s.source == previous && s.selected == selected && s.redo.len() == 1
        );
        s.update(&[Redo], 0);
        assert_eq!(s.source.objects.len(), 2);
    }
    #[test]
    fn recovery_failure_preserves_pen_errors_and_exit_controls() {
        let mut s = blank();
        s.update(&[Key(49), Key(90)], 0);
        let help = s.recovery_warning("access denied");
        for text in [
            "Recovery failed",
            "Enter finish",
            "Esc cancel",
            "then S",
            "Click or drag",
            "Backspace",
        ] {
            assert!(help.contains(text), "{help}");
        }
        let committed = s.source.clone();
        s.update(
            &[
                Down(p(20, 20)),
                Down(p(120, 120)),
                Down(p(20, 120)),
                Down(p(120, 20)),
                Key(13),
            ],
            0,
        );
        let error = s.recovery_warning("access denied");
        for text in [
            "Recovery failed",
            "Enter finish",
            "Esc cancel",
            "then S",
            "crosses",
        ] {
            assert!(error.contains(text), "{error}");
        }
        assert!(!error.contains("Press S"));
        assert!(s.update(&[Key(27)], 0).dirty);
        assert!(s.source == committed && s.pen.is_none());
        assert!(
            s.recovery_warning("access denied")
                .contains("Press S to save")
        );
    }

    #[test]
    fn pen_budget_and_cancel() {
        let mut s = blank();
        s.update(&[Key(90)], 0);
        for i in 0..32 {
            s.update(&[Down(p(10 + i * 10, 20)), Up], 0);
        }
        assert!(s.update(&[Down(p(0, 90))], 0).status.contains("32 anchors"));
        assert!(s.update(&[Key(90)], 0).status.contains("width and height"));
        assert!(!s.update(&[Key(27)], 0).dirty);
        assert!(s.undo.is_empty());
    }
}
