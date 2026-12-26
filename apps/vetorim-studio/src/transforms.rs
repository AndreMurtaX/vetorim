use super::Studio;
impl Studio {
    pub(super) fn require_flat(&self, index: usize) -> Result<(), String> {
        if self
            .engine
            .world_matrix(index)
            .is_some_and(|m| m.is_translation())
        {
            Ok(())
        } else {
            Err("Reset layer and ancestor rotation and scale before this edit".into())
        }
    }
    pub(super) fn require_flat_parent(&self, index: usize) -> Result<(), String> {
        if let Some(parent) = self.source.parent_indices()?[index] {
            self.require_flat(parent)?;
        }
        Ok(())
    }
    pub(super) fn set_transform(&mut self, angle: i16, x: i16, y: i16) -> Result<(), String> {
        let i = self.selected.ok_or("Select a layer first")?;
        let mut next = self.source.clone();
        let o = &mut next.objects[i];
        if (o.angle, o.scale_x_percent, o.scale_y_percent) == (angle, x, y) {
            return Ok(());
        }
        o.angle = angle;
        o.scale_x_percent = x;
        o.scale_y_percent = y;
        self.commit_tree(next, i)
    }
}

use super::{Arrow, Engine, Frame, Input, Point, load};

pub(super) struct Draft {
    layer: usize,
    preview: Engine,
    values: [i16; 3],
    original: [i16; 3],
    active: usize,
    center: Point,
    drag: Option<(Point, i16)>,
}

impl Draft {
    // Keep the controls usable even for tiny, mirrored and offstage layers.
    fn handles(&self) -> [Point; 3] {
        let Point { x, y } = self.center;
        [
            Point { x, y: y - 56 },
            Point { x: x + 56, y },
            Point { x, y: y + 56 },
        ]
    }
    pub(super) fn frame(&self, s: &Studio) -> Frame {
        let [turn, x, y] = self.handles();
        let [a, sx, sy] = self.values;
        let status = if s.message.is_empty() {
            format!(
                "{} | 1 Turn {a} deg   2 X {sx}%   3 Y {sy}% | Arrows adjust, X/Y flip, R reset, Enter apply, Esc cancel",
                ["Turn", "Scale X", "Scale Y"][self.active]
            )
        } else {
            format!("{} | Enter apply, Esc cancel", s.message)
        };
        Frame {
            status,
            figures: self.preview.frame(),
            background: self.preview.background,
            dirty: s.recovered || s.source != s.saved || self.values != self.original,
            selected: Some(self.layer),
            path: Some(vec![self.center, turn, self.center, x, self.center, y]),
            active_point: Some(self.handles()[self.active]),
        }
    }
    fn adjust(&mut self, s: &Studio, input: Input) -> Result<(), String> {
        let mut values = self.values;
        if !matches!(input, Input::Drag(_) | Input::Key(16..=18)) {
            self.drag = None;
        }
        match input {
            Input::Down(p) => {
                let Some(index) = self
                    .handles()
                    .iter()
                    .position(|h| p.x.abs_diff(h.x) <= 10 && p.y.abs_diff(h.y) <= 10)
                else {
                    return Err("Drag the top handle to turn, right for X or bottom for Y".into());
                };
                self.active = index;
                self.drag = Some((p, values[index]));
            }
            Input::Drag(p) => {
                let Some((start, initial)) = self.drag else {
                    return Ok(());
                };
                let delta = match self.active {
                    0 => {
                        if p == self.center {
                            return Ok(());
                        }
                        let theta = |q: Point| {
                            (f64::from(q.y) - f64::from(self.center.y))
                                .atan2(f64::from(q.x) - f64::from(self.center.x))
                        };
                        ((theta(p) - theta(start)).to_degrees() + 180.).rem_euclid(360.) - 180.
                    }
                    1 => f64::from(p.x) - f64::from(start.x),
                    _ => f64::from(p.y) - f64::from(start.y),
                };
                values[self.active] = (f64::from(initial) + delta.round()) as i16;
            }
            Input::Up | Input::Key(16..=18) => {}
            Input::Key(n @ 49..=51) => self.active = (n - 49) as usize,
            Input::Key(9) => self.active = (self.active + 1) % 3,
            Input::Key(88) => values[1] *= -1,
            Input::Key(89) => values[2] *= -1,
            Input::Key(82) => values = [0, 100, 100],
            Input::Arrow(direction) => {
                let delta = if matches!(direction, Arrow::Right | Arrow::Up) {
                    1
                } else {
                    -1
                };
                values[self.active] += delta;
            }
            _ => return Err("Finish the transform first".into()),
        }
        if values != self.values {
            let mut next = s.source.clone();
            let o = &mut next.objects[self.layer];
            [o.angle, o.scale_x_percent, o.scale_y_percent] = values;
            self.preview = load(&next)?;
            self.values = values;
        }
        Ok(())
    }
}
impl Studio {
    pub(super) fn transform_input(&mut self, input: Input) -> Result<(), String> {
        if !matches!(input, Input::Up | Input::Key(16..=18)) {
            self.message.clear();
        }
        if let Some(mut draft) = self.transforming.take() {
            if input == Input::Key(27) {
                return Ok(());
            }
            if input == Input::Key(13) {
                let [a, x, y] = draft.values;
                let result = self.set_transform(a, x, y);
                if result.is_err() {
                    self.transforming = Some(draft);
                }
                return result;
            }
            let result = draft.adjust(self, input);
            self.transforming = Some(draft);
            return result;
        }
        if self.drag.is_some()
            || self.drag_start.is_some()
            || self.targeting
            || self.choosing_parent
            || self.choosing_action.is_some()
            || self.pending_stop.is_some()
        {
            return Err("Finish the current edit first".into());
        }
        let layer = self.selected.ok_or("Select a layer first")?;
        let o = &self.source.objects[layer];
        let values = [o.angle, o.scale_x_percent, o.scale_y_percent];
        let p = self.engine.world_pos(layer).ok_or("Missing layer origin")?;
        self.transforming = Some(Draft {
            layer,
            preview: load(&self.source)?,
            values,
            original: values,
            active: 0,
            center: Point {
                x: p.x.clamp(12, 830),
                y: p.y.clamp(70, 470),
            },
            drag: None,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::{Input, Point, Scene, Studio, recipe};
    const VANE: &str = include_str!("../../../examples/vane.json");
    fn drawing() -> Scene {
        Scene::parse(VANE.as_bytes()).unwrap()
    }
    #[test]
    fn vane_history_and_coordinates() {
        let mut s = Studio::new(drawing()).unwrap();
        let blade = Point { x: 420, y: 300 };
        assert_eq!(s.engine.pick(blade), Some(2));
        assert_eq!(
            s.engine.frame()[2].selection_box(),
            (Point { x: 400, y: 230 }, Point { x: 440, y: 380 })
        );
        s.select_layer(2).unwrap();
        assert!(s.reparent(None).is_err());
        assert!(s.place_selected(blade).is_err());
        s.select_layer(3).unwrap();
        assert!(s.reparent(Some(1)).is_err());
        s.select_layer(1).unwrap();
        assert!(s.ungroup().is_err());
        assert!(s.set_transform(0, 0, 100).is_err());
        assert!(s.undo.is_empty() && s.source == drawing());
        s.set_transform(0, 100, 100).unwrap();
        assert_eq!(s.engine.pick(blade), Some(0));
        s.handle(&Input::Undo).unwrap();
        assert!(s.source == drawing());
        s.handle(&Input::Redo).unwrap();
        s.ungroup().unwrap();
    }
    #[test]
    fn vane_recipe_roundtrip() {
        let reset = recipe::apply(drawing(), "select-id hub\ntransform reset").unwrap();
        let mut bytes = Vec::new();
        reset.source.write_to(&mut bytes).unwrap();
        let json = std::str::from_utf8(&bytes).unwrap();
        assert!(!json.contains("angle") && !json.contains("_percent"));
        let restored = recipe::apply(
            Scene::parse(&bytes).unwrap(),
            "select-id hub\ntransform 90 150 -50",
        )
        .unwrap();
        bytes.clear();
        restored.source.write_to(&mut bytes).unwrap();
        assert!(Scene::parse(&bytes).unwrap() == drawing());
        let path = std::env::temp_dir().join(format!("vetorim-vane-{}.svg", std::process::id()));
        vetorim_render::svg::write_new(&path, restored.engine.background, &restored.engine.frame())
            .unwrap();
        let svg = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(
            svg.replace(" -0 ", " 0 ")
                .contains("matrix(0 1.5 0.5 0 400 230)"),
            "{svg}"
        );
    }
    #[test]
    fn vane_rejects_partial_recipe() {
        assert!(recipe::apply(drawing(), "drag 420 300 440 300\nopacity 50").is_err());
        let s = recipe::apply(drawing(), "select 420 300\nopacity 50").unwrap();
        assert_eq!(s.source.objects[2].opacity, 50);
    }
    #[test]
    fn transform_handles_preview_and_history() {
        use Input::*;
        let mut s = Studio::new(drawing()).unwrap();
        s.select_layer(1).unwrap();
        let turn = Point { x: 400, y: 144 };
        let right = Point { x: 456, y: 200 };
        let down = Point { x: 400, y: 256 };
        let frame = s.update(
            &[
                ShiftKey(70),
                Key(82),
                Down(turn),
                Drag(right),
                Up,
                Down(right),
                Drag(Point { x: 506, y: 200 }),
                Up,
                Down(down),
                Drag(Point { x: 400, y: 206 }),
                Up,
                Key(89),
            ],
            0,
        );
        assert!(frame.figures == s.engine.frame() && !frame.dirty);
        assert_eq!(frame.active_point, Some(down));
        let changed = s.update(&[Key(50), Arrow(crate::Arrow::Right), Key(88)], 0);
        assert!(changed.dirty && changed.figures != s.engine.frame());
        assert_eq!(changed.figures[2].pos, Point { x: 400, y: 170 });
        assert!(s.source == drawing() && s.undo.is_empty());
        s.update(&[Key(13), Key(46)], 0);
        assert_eq!(s.source.objects[1].scale_x_percent, -151);
        assert!(s.undo.len() == 1 && s.engine.frame() == changed.figures);
        s.update(&[Undo], 0);
        assert!(s.source == drawing());
        s.update(&[Redo], 0);
        assert!(s.engine.frame() == changed.figures);
    }
    #[test]
    fn transform_nested_cancel_invalid_and_release() {
        use Input::*;
        let mut s = Studio::new(drawing()).unwrap();
        s.select_layer(2).unwrap();
        let f = s.update(
            &[
                ShiftKey(70),
                Key(88),
                Key(89),
                Key(49),
                Arrow(crate::Arrow::Left),
            ],
            0,
        );
        assert!(f.dirty && f.figures != s.engine.frame());
        let before = s.transforming.as_ref().unwrap().values;
        assert_eq!(before, [-1, -100, -100]);
        let f = s.update(
            &[
                Down(Point { x: 456, y: 230 }),
                Drag(Point { x: 556, y: 230 }),
            ],
            0,
        );
        assert!(f.status.contains("percent"));
        assert_eq!(s.transforming.as_ref().unwrap().values, before);
        s.update(&[Up, Key(32), Undo, New, ShiftKey(77), Key(27), Key(46)], 0);
        assert!(
            s.transforming.is_none() && !s.preview && s.source == drawing() && s.undo.is_empty()
        );
        s.update(
            &[
                Down(Point { x: 210, y: 120 }),
                Drag(Point { x: 220, y: 120 }),
                ShiftKey(70),
                Up,
            ],
            0,
        );
        assert!(s.transforming.is_none() && s.drag_start.is_none() && s.undo.len() == 1);
        s.update(&[ShiftKey(70), Key(13)], 0);
        assert!(s.transforming.is_none() && s.undo.len() == 1);
    }
    #[test]
    fn transform_rejected_drag_keeps_feedback() {
        use Input::*;
        let mut s = Studio::new(drawing()).unwrap();
        s.select_layer(1).unwrap();
        let f = s.update(
            &[
                ShiftKey(70),
                Down(Point { x: 456, y: 200 }),
                Drag(Point { x: 306, y: 200 }),
                Up,
            ],
            0,
        );
        assert!(f.status.contains("percent") && s.recovery_warning("error").contains("percent"));
        assert!(s.transforming.as_ref().unwrap().drag.is_none());
        assert!(!f.dirty && s.source == drawing() && s.undo.is_empty());
        let f = s.update(&[Arrow(crate::Arrow::Right)], 0);
        assert!(f.dirty && s.message.is_empty());
    }
    #[test]
    fn vane_source_limits() {
        for n in ["null", "0", "-9", "1001", "-32768", "12.5"] {
            assert!(
                Scene::parse(VANE.replace(":150,", &format!(":{n},")).as_bytes())
                    .and_then(|s| s.validate())
                    .is_err()
            );
        }
        assert!(
            Scene::parse(VANE.replace(":90,", ":3601,").as_bytes())
                .and_then(|s| s.validate())
                .is_err()
        );
        let mut scene = drawing();
        scene.objects[1].parent = Some("panel".into());
        scene.objects[3].parent = Some("blade".into());
        for scale in [10, 1000] {
            for o in &mut scene.objects {
                o.scale_x_percent = scale;
            }
            assert!(scene.validate().is_err());
        }
    }
}
