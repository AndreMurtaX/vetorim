//! Edit one local property curve without advancing the scene clock.
use super::{Arrow, Engine, Frame, Input, Point, Studio, load};

type Key = [i16; 2];
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Curve {
    Opacity,
    Rotation,
}
use Curve::{Opacity, Rotation};
impl Curve {
    fn point(self, [t, v]: Key) -> Point {
        Point {
            x: 50 + (i32::from(t) * 4 + 2) / 5,
            y: match self {
                Opacity => 500 - i32::from(v) * 2,
                Rotation => 400 - (f64::from(v) / 36.).round() as i32,
            },
        }
    }
    fn value(self, y: i32) -> i16 {
        match self {
            Opacity => ((501 - y) / 2) as i16,
            Rotation => ((400 - y) * 36) as i16,
        }
    }
    fn current(self, s: &Studio, i: usize) -> Vec<Key> {
        let Some(m) = s.source.objects[i].motion.as_ref() else {
            return vec![];
        };
        match self {
            Opacity => m
                .opacity_keys
                .iter()
                .map(|key| key.map(|v| v as i16))
                .collect(),
            Rotation => m.rotation_keys.clone(),
        }
    }
}
pub(super) struct Draft {
    pub(super) curve: Curve,
    layer: usize,
    keys: Vec<Key>,
    active: usize,
    drag: Option<(Point, Key)>,
    preview: Engine,
    ms: u32,
}

fn assign(curve: Curve, s: &Studio, i: usize, keys: &[Key]) -> Result<super::Scene, String> {
    let mut next = s.source.clone();
    let m = next.objects[i]
        .motion
        .get_or_insert_with(super::stationary_motion);
    match curve {
        Opacity => {
            m.opacity_keys = keys.iter().map(|k| k.map(|v| v as u16)).collect();
            if !m.valid_opacity_keys() {
                return Err("Use up to 32 ordered keys, time 1-999 and opacity 0-100".into());
            }
        }
        Rotation => {
            m.rotation_keys = keys.to_vec();
            if !m.valid_rotation_keys() {
                return Err(
                    "Use up to 32 ordered keys, time 1-999 and degrees within +/-3600".into(),
                );
            }
        }
    }
    Ok(next)
}

impl Draft {
    fn sample(&mut self, s: &Studio, keys: Vec<Key>, active: usize) -> Result<(), String> {
        let scene = assign(self.curve, s, self.layer, &keys)?;
        let period = scene.objects[self.layer].motion.as_ref().unwrap().period_ms;
        let t = keys.get(active).map_or(0, |k| k[0] as u32);
        let ms = ((period * t + 500) / 1000).min(period - 1);
        let mut preview = load(&scene)?;
        preview.seek_track(self.layer, ms)?;
        self.preview = preview;
        self.ms = ms;
        self.keys = keys;
        self.active = active;
        Ok(())
    }
    fn adjust(&mut self, s: &Studio, input: Input) -> Result<(), String> {
        let mut keys = self.keys.clone();
        let mut i = self.active;
        if !matches!(input, Input::Drag(_) | Input::Key(16..=18)) {
            self.drag = None;
        }
        match input {
            Input::Up | Input::Key(16..=18) => return Ok(()),
            Input::Down(p) => {
                if let Some(index) = keys
                    .iter()
                    .enumerate()
                    .filter_map(|(j, &k)| {
                        let q = self.curve.point(k);
                        let dx = q.x.abs_diff(p.x);
                        let dy = q.y.abs_diff(p.y);
                        if dx <= 9 && dy <= 9 {
                            Some((dx * dx + dy * dy, j))
                        } else {
                            None
                        }
                    })
                    .min()
                    .map(|(_, j)| j)
                {
                    i = index;
                } else {
                    if !(51..850).contains(&p.x) || !(300..=500).contains(&p.y) {
                        return Err("Click inside the graph between the fixed endpoints".into());
                    }
                    let key = [((p.x - 50) * 5 + 2) as i16 / 4, self.curve.value(p.y)];
                    i = keys.partition_point(|k| k[0] < key[0]);
                    if keys.get(i).is_some_and(|k| k[0] == key[0]) {
                        return Err("Time occupied. Drag the existing key".into());
                    }
                    keys.insert(i, key);
                }
                self.sample(s, keys, i)?;
                self.drag = Some((p, self.keys[i]));
                return Ok(());
            }
            Input::Drag(p) => {
                let Some((start, [t, v])) = self.drag else {
                    return Ok(());
                };
                let delta = |a: i32, b: i32, scale: f64| {
                    ((f64::from(a) - f64::from(b)) * scale).round() as i64
                };
                let (scale, min, max) = match self.curve {
                    Opacity => (0.5, 0, 100),
                    Rotation => (36., -3600, 3600),
                };
                keys[i] = [
                    (i64::from(t) + delta(p.x, start.x, 1.25)).clamp(1, 999) as i16,
                    (i64::from(v) + delta(start.y, p.y, scale)).clamp(min, max) as i16,
                ];
            }
            _ if keys.is_empty() => return Err("Click inside the graph to add a key".into()),
            Input::Key(9) => i = (i + 1) % keys.len(),
            Input::ShiftKey(9) => i = (i + keys.len() - 1) % keys.len(),
            Input::Key(46 | 8) => {
                keys.remove(i);
                i = i.min(keys.len().saturating_sub(1));
            }
            Input::Key(k @ (33 | 34)) if self.curve == Rotation => {
                keys[i][1] += if k == 33 { 90 } else { -90 }
            }
            Input::Arrow(dir) => match dir {
                Arrow::Left => keys[i][0] -= 1,
                Arrow::Right => keys[i][0] += 1,
                Arrow::Up => keys[i][1] += 1,
                Arrow::Down => keys[i][1] -= 1,
            },
            _ => return Err("Apply keys with Enter or cancel with Esc".into()),
        }
        self.sample(s, keys, i)
    }
    pub(super) fn readout(&self) -> String {
        self.keys.get(self.active).copied().map_or_else(
            || {
                match self.curve {
                    Opacity => "Opacity | Click to add a key",
                    Rotation => "Rotation | Click to add a key, PgUp/PgDn +/-90 deg",
                }
                .into()
            },
            |[t, v]| {
                format!(
                    "Key {}/{} | {t}/1000 at {} ms | {v}{}",
                    self.active + 1,
                    self.keys.len(),
                    self.ms,
                    match self.curve {
                        Opacity => "%",
                        Rotation => " deg",
                    }
                )
            },
        )
    }
    pub(super) fn frame(&self, s: &Studio) -> Frame {
        let active = self.keys.get(self.active).copied();
        let info = self.readout();
        let status = if s.message.is_empty() {
            format!("{info} | Tab next, arrows adjust, Del remove, Enter apply, Esc cancel")
        } else {
            format!("{} | Enter apply, Esc cancel", s.message)
        };
        let (border, rest) = match self.curve {
            Opacity => (vec![[1000, 100], [1000, 0], [0, 0], [0, 100]], 100),
            Rotation => (
                vec![
                    [1000, 0],
                    [1000, -3600],
                    [0, -3600],
                    [0, 3600],
                    [1000, 3600],
                    [1000, 0],
                    [0, 0],
                ],
                0,
            ),
        };
        let path = border
            .into_iter()
            .chain(self.keys.iter().copied())
            .chain(std::iter::once([1000, rest]))
            .map(|k| self.curve.point(k))
            .collect();
        Frame {
            status,
            figures: self.preview.frame(),
            background: self.preview.background,
            dirty: s.recovered
                || s.source != s.saved
                || self.curve.current(s, self.layer) != self.keys,
            selected: None,
            path: Some(path),
            active_point: active.map(|k| self.curve.point(k)),
        }
    }
}

impl Studio {
    fn commit_curve(&mut self, curve: Curve, i: usize, keys: &[Key]) -> Result<(), String> {
        if keys == curve.current(self, i) {
            return Ok(());
        }
        let scene = assign(curve, self, i, keys)?;
        if let Some(script) = &self.controller {
            Self::link_scene(&scene, script)?;
        }
        self.commit_tree(scene, i)
    }
    pub(super) fn property_key(
        &mut self,
        curve: Curve,
        time: &str,
        value: Option<&str>,
    ) -> Result<(), String> {
        let i = self.selected.ok_or("Select a layer first")?;
        let mut keys = curve.current(self, i);
        let time = time.parse::<i16>().map_err(|_| "Expected a key time")?;
        let index = keys.binary_search_by_key(&time, |k| k[0]);
        if let Some(value) = value {
            let key = [time, value.parse().map_err(|_| "Expected a whole number")?];
            match index {
                Ok(j) => keys[j] = key,
                Err(j) => keys.insert(j, key),
            }
        } else {
            keys.remove(index.map_err(|_| "No key at this time")?);
        }
        self.commit_curve(curve, i, &keys)
    }
    pub(super) fn curve_input(&mut self, input: Input) -> Result<(), String> {
        if !matches!(input, Input::Up | Input::Key(16..=18)) {
            self.message.clear();
        }
        if let Some(mut draft) = self.curve_edit.take() {
            if input == Input::Key(27) {
                return Ok(());
            }
            if input == Input::Key(13) {
                let result = self.commit_curve(draft.curve, draft.layer, &draft.keys);
                if result.is_err() {
                    self.curve_edit = Some(draft);
                }
                return result;
            }
            let result = draft.adjust(self, input);
            self.curve_edit = Some(draft);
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
        let curve = if input == Input::ShiftKey(82) {
            Rotation
        } else {
            Opacity
        };
        let mut draft = Draft {
            curve,
            layer,
            keys: vec![],
            active: 0,
            drag: None,
            preview: load(&self.source)?,
            ms: 0,
        };
        let keys = curve.current(self, layer);
        if !keys.is_empty() {
            draft.sample(self, keys, 0)?;
        }
        self.curve_edit = Some(draft);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Scene, recipe};
    use Input::{Down, Drag, Key as K, Redo, ShiftKey as S, Undo, Up};
    fn rotor() -> Scene {
        Scene::parse(include_bytes!("../../../examples/rotor.json")).unwrap()
    }
    #[test]
    fn rotation_graph_dirty_recovery_readout() {
        let mut s = Studio::new(rotor()).unwrap();
        s.select_layer(0).unwrap();
        s.update(&[S(39)], 0);
        assert!(s.saved != s.source);
        let first = s.update(&[S(82)], 0);
        let next = s.update(&[Input::Arrow(Arrow::Up)], 0);
        assert_eq!(first.active_point, next.active_point);
        let warning = s.recovery_warning("unavailable");
        for expected in [
            "Recovery failed",
            "500/1000",
            "2000 ms",
            "721 deg",
            "Esc cancel",
            "then S",
        ] {
            assert!(warning.contains(expected), "{warning}");
        }
        s.update(&[Down(Point { x: 450, y: 460 }), Up], 0);
        let warning = s.recovery_warning("unavailable");
        assert!(warning.contains("721 deg") && warning.contains("occupied"));
    }
    #[test]
    fn rotation_graph_steps_and_history() {
        let mut s = Studio::new(rotor())
            .unwrap()
            .with_controller(std::path::Path::new("../../examples/rotor.vts"))
            .unwrap();
        s.select_layer(0).unwrap();
        let frame = s.update(&[S(82)], 0);
        assert!(
            frame.status.contains("720 deg")
                && frame.active_point == Some(Point { x: 450, y: 380 })
        );
        assert_eq!(frame.figures[1].pos, Point { x: 490, y: 280 });
        let f = s.update(&[K(9), K(33), K(33)], 0);
        assert!(f.status.contains("90 deg") && f.dirty);
        assert_eq!(f.figures[1].pos, Point { x: 400, y: 250 });
        assert!(s.source == rotor() && s.undo.is_empty());
        s.update(&[K(13), K(46)], 0);
        let mut expected = rotor();
        expected.objects[0].motion.as_mut().unwrap().rotation_keys[1] = [750, 90];
        assert!(s.source == expected && s.undo.len() == 1 && s.controller.is_some());
        s.update(&[Undo], 0);
        assert!(s.source == rotor());
        s.update(&[Redo], 0);
        let mut bytes = Vec::new();
        s.source.write_to(&mut bytes).unwrap();
        assert!(Scene::parse(&bytes).unwrap() == expected);
        s.update(&[S(65), K(46), K(13)], 0);
        assert_eq!(Rotation.current(&s, 0), [[500, 720], [750, 90]]);
        assert_eq!(Opacity.current(&s, 0), [[500, 100]]);
    }
    #[test]
    fn rotation_graph_drag_cancel_and_limits() {
        let mut s = Studio::new(rotor()).unwrap();
        s.select_layer(0).unwrap();
        let point = Rotation.point([500, 720]);
        let f = s.update(
            &[S(82), Down(point), Drag(Rotation.point([750, 720])), Up],
            0,
        );
        assert!(f.status.contains("ordered") && !f.dirty);
        let f = s.update(
            &[
                Down(point),
                Drag(Rotation.point([400, -360])),
                Up,
                Input::Arrow(Arrow::Up),
                K(34),
            ],
            0,
        );
        assert!(f.status.contains("-449 deg"));
        s.update(&[K(46), K(27), K(46)], 0);
        assert!(s.source == rotor() && s.undo.is_empty());
        s.select_layer(1).unwrap();
        let f = s.update(
            &[
                S(82),
                Down(Rotation.point([500, -3600])),
                Up,
                Input::Arrow(Arrow::Down),
            ],
            0,
        );
        assert!(f.status.contains("3600"));
        s.update(&[K(13)], 0);
        assert_eq!(Rotation.current(&s, 1), [[500, -3600]]);
        assert!(s.source.objects[1].motion.as_ref().unwrap().playing);
        s.update(
            &[
                Undo,
                // Use the root-level R stroke. The blade has a rotated parent.
                Down(Point { x: 200, y: 422 }),
                Drag(Point { x: 201, y: 422 }),
                S(82),
                Up,
            ],
            0,
        );
        assert!(s.curve_edit.is_none() && s.drag_start.is_none());
        assert_eq!(s.source.objects[3].pos.x, 199);
    }
    #[test]
    fn rotation_graph_recipes() {
        let s = recipe::apply(
            rotor(),
            "select-id hub\nrotation-key 750 90\nrotation-key 250 -45\nremove-rotation-key 500",
        )
        .unwrap();
        assert_eq!(Rotation.current(&s, 0), [[250, -45], [750, 90]]);
        assert_eq!(Opacity.current(&s, 0), [[250, 60], [500, 100]]);
        for bad in [
            "rotation-key 0 20",
            "rotation-key 1000 0",
            "rotation-key 500 -3601",
            "remove-rotation-key 3",
            "rotation-key 5 6.5",
            "opacity-key 250 -1",
        ] {
            assert!(recipe::apply(rotor(), &format!("select-id hub\n{bad}")).is_err());
        }
    }
    fn pulse() -> Scene {
        Scene::parse(include_bytes!("../../../examples/pulse.json")).unwrap()
    }
    #[test]
    fn opacity_graph_isolated_preview_and_history() {
        let mut s = Studio::new(pulse())
            .unwrap()
            .with_controller(std::path::Path::new("../../examples/pulse.vts"))
            .unwrap();
        s.select_layer(0).unwrap();
        let f = s.update(&[S(65)], 0);
        assert!(s.keyframes().is_none() && f.status.contains("500 ms"));
        assert_eq!((f.figures[1].alpha, f.figures[2].alpha), (0, 255));
        assert_eq!(f.active_point, Some(Point { x: 250, y: 500 }));
        let f = s.update(
            &[
                Down(Opacity.point([250, 0])),
                Drag(Opacity.point([500, 50])),
                Up,
                Input::Arrow(Arrow::Up),
                Input::Arrow(Arrow::Right),
            ],
            0,
        );
        assert!(f.status.contains("501/1000") && f.dirty);
        assert_eq!((f.figures[1].alpha, f.figures[2].alpha), (52, 255));
        assert!(s.source == pulse() && s.undo.is_empty());
        let f = s.update(
            &[
                Down(Opacity.point([501, 51])),
                Drag(Opacity.point([750, 100])),
                Up,
            ],
            0,
        );
        assert!(f.status.contains("ordered"));
        assert!(s.curve_edit.as_ref().unwrap().drag.is_none());
        s.update(&[K(9), K(46), K(13), K(46)], 0);
        assert_eq!(Opacity.current(&s, 0), [[501, 51]]);
        assert!(s.undo.len() == 1 && s.controller.is_some());
        s.update(&[Undo], 0);
        assert!(s.source == pulse());
        s.update(&[Redo], 0);
        assert_eq!(Opacity.current(&s, 0), [[501, 51]]);
        let mut bytes = Vec::new();
        s.source.write_to(&mut bytes).unwrap();
        assert!(Scene::parse(&bytes).unwrap() == s.source);
    }
    #[test]
    fn opacity_graph_static_and_cancel() {
        let mut s = Studio::new(pulse()).unwrap();
        s.select_layer(1).unwrap();
        let p = Opacity.point([500, 50]);
        s.update(&[S(65), Down(p), Up, K(46), K(13)], 0);
        assert!(s.source == pulse() && s.undo.is_empty());
        s.update(&[S(65), Down(p), Up, K(32), S(70), Undo, K(27), K(46)], 0);
        assert!(s.source == pulse() && s.undo.is_empty() && !s.preview && s.transforming.is_none());
        s.update(&[S(65), Down(p), Up, K(13)], 0);
        let motion = s.source.objects[1].motion.as_ref().unwrap();
        assert!(motion.playing && motion.period_ms == 2000 && motion.delta == Point::default());
        assert_eq!(motion.opacity_keys, [[500, 50]]);
        s.update(
            &[
                Undo,
                Down(Point { x: 620, y: 250 }),
                Drag(Point { x: 640, y: 250 }),
                S(65),
                Up,
            ],
            0,
        );
        assert!(s.curve_edit.is_none() && s.drag_start.is_none() && s.undo.len() == 1);
    }
    #[test]
    fn opacity_graph_recipe_limits() {
        let s = recipe::apply(
            pulse(),
            "select-id beacon\nopacity-key 250 40\nopacity-key 500 90\nremove-opacity-key 750",
        )
        .unwrap();
        assert_eq!(Opacity.current(&s, 0), [[250, 40], [500, 90]]);
        for command in [
            "opacity-key 0 10",
            "opacity-key 501 101",
            "remove-opacity-key 300",
            "opacity-key 1000 50",
        ] {
            assert!(recipe::apply(pulse(), &format!("select-id beacon\n{command}")).is_err());
        }
        let mut scene = pulse();
        scene.objects[0].motion.as_mut().unwrap().opacity_keys =
            (1..=32).map(|i| [i, 50]).collect();
        let mut s = Studio::new(scene.clone()).unwrap();
        s.select_layer(0).unwrap();
        let f = s.update(&[S(65), Down(Opacity.point([500, 50])), Up], 0);
        assert!(f.status.contains("32") && !f.dirty);
        s.update(&[K(13)], 0);
        assert!(s.source == scene && s.undo.is_empty());
    }
}
