//! Inspect one layer's authored cycle without running its controller.
use super::{Arrow, Engine, Frame, Input, Point, Shape, Studio, load};
use vetorim_format::Lettering;
use vetorim_render::Figure;

pub(super) struct Overview {
    layer: usize,
    engine: Engine,
    ms: u32,
    dragging: bool,
}

impl Studio {
    pub(super) fn overview_input(&mut self, input: Input) -> Result<(), String> {
        let Some(view) = &mut self.overview else {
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
            self.overview = Some(Overview {
                layer,
                engine: load(&self.source)?,
                ms: 0,
                dragging: false,
            });
            self.message.clear();
            return Ok(());
        };
        if matches!(input, Input::Key(27 | 13) | Input::ShiftKey(88)) {
            self.overview = None;
            return Ok(());
        }
        let Some(m) = &self.source.objects[view.layer].motion else {
            return Ok(());
        };
        let last = m.period_ms - 1;
        let sample = |x: i32| {
            (((x.clamp(150, 850) - 150) as u64 * u64::from(m.period_ms) + 350) / 700) as u32
        };
        if !matches!(input, Input::Drag(_)) {
            view.dragging = false;
        }
        let ms = match input {
            Input::Down(p) if (150..=850).contains(&p.x) && (359..=521).contains(&p.y) => {
                view.dragging = true;
                sample(p.x)
            }
            Input::Drag(p) if view.dragging => sample(p.x),
            Input::Arrow(Arrow::Left) => view.ms.saturating_sub(1),
            Input::Arrow(Arrow::Right) => view.ms + 1,
            Input::Key(9) => step_key(m, view.ms, false),
            Input::ShiftKey(9) => step_key(m, view.ms, true),
            Input::Key(36) => 0,
            Input::Key(35) => last,
            Input::Key(k @ 49..=51) => (m.period_ms * (k - 48) + 2) / 4,
            _ => return Ok(()),
        }
        .min(last);
        view.engine.seek_track(view.layer, ms)?;
        view.ms = ms;
        Ok(())
    }
}

fn rect(x: i32, y: i32, w: i32, h: i32, rgb: u32) -> Figure {
    Figure {
        pos: Point { x, y },
        size: Point { x: w, y: h },
        rgb,
        shape: Shape::Rect,
        alpha: 255,
        gradient: None,
        transform: None,
    }
}
fn label(x: i32, y: i32, text: &str, color: u32) -> Figure {
    Figure {
        shape: Shape::Text(Lettering::try_from(text.to_string()).unwrap()),
        ..rect(x, y, text.len() as i32 * 10, 13, color)
    }
}
fn markers(m: &crate::Motion) -> [Vec<(u64, u64)>; 4] {
    let mut rows: [Vec<(u64, u64)>; 4] = Default::default();
    let mut weight = 0;
    let total = (0..m.waypoints.len() + 2)
        .map(|i| u64::from(m.leg_weight(i)))
        .sum();
    if m.delta != Point::default() || !m.waypoints.is_empty() {
        for i in 0..=m.waypoints.len() {
            weight += u64::from(m.leg_weight(i));
            rows[0].push((weight, total));
        }
    }
    rows[1].extend(m.opacity_keys.iter().map(|k| (k[0].into(), 1000)));
    rows[2].extend(m.rotation_keys.iter().map(|k| (k[0] as u64, 1000)));
    if m.shape_target.is_some() {
        rows[3].push((1, 2));
    }

    rows
}
fn step_key(m: &crate::Motion, ms: u32, back: bool) -> u32 {
    let mut times = vec![0];
    for (n, d) in markers(m).into_iter().flatten() {
        times.push((((n * u64::from(m.period_ms) + d / 2) / d) as u32).min(m.period_ms - 1));
    }
    times.sort_unstable();
    times.dedup();
    if back {
        times
            .iter()
            .rev()
            .copied()
            .find(|&v| v < ms)
            .unwrap_or(*times.last().unwrap())
    } else {
        times.into_iter().find(|&v| v > ms).unwrap_or(0)
    }
}
fn offset(value: u64, total: u64) -> i32 {
    150 + ((700 * value + total / 2) / total) as i32
}
impl Overview {
    pub(super) fn frame(&self, s: &Studio) -> Frame {
        let o = &s.source.objects[self.layer];
        let mut figures = self.engine.frame();
        let mut rows: [Vec<i32>; 4] = Default::default();
        let mut status = format!(
            "Tracks | {} | Tab keys, Esc close",
            o.id.chars().take(24).collect::<String>()
        );
        figures.push(rect(20, 321, 860, 210, 0x101c30));
        if let Some(m) = &o.motion {
            let period = u64::from(m.period_ms);
            status.push_str(&format!(" | {} / {} ms | Local cycle", self.ms, period));
            rows = markers(m).map(|row| row.into_iter().map(|(n, d)| offset(n, d)).collect());
            figures.push(label(
                40,
                336,
                &format!("LOCAL TIME   {} / {} MS", self.ms, period),
                0xffffff,
            ));
            figures.push(label(
                678,
                336,
                if m.playing {
                    "AUTOPLAY"
                } else {
                    "PAUSED AT START"
                },
                0xc3cfe4,
            ));
        } else {
            status.push_str(" | Static layer");
            figures.push(label(40, 336, "STATIC LAYER", 0xffffff));
        }
        for (i, (name, color)) in [
            ("POSITION", 0x4ccfd5),
            ("OPACITY", 0xfbc164),
            ("ROTATION", 0xb89cff),
            ("SHAPE", 0x67e0a5),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 380 + i as i32 * 40;
            figures.push(label(40, y - 6, name, color));
            if rows[i].is_empty() {
                figures.push(label(165, y - 6, "NO KEYS", 0x8497b4));
                continue;
            }
            figures.push(rect(150, y - 1, 700, 3, 0x526782));
            for x in [150, 850].iter().chain(&rows[i]) {
                figures.push(rect(x - 5, y - 5, 11, 11, color));
            }
        }
        if let Some(m) = &o.motion {
            figures.push(rect(
                offset(self.ms.into(), m.period_ms.into()) - 1,
                360,
                3,
                160,
                0xffffff,
            ));
        }
        Frame {
            figures,
            status,
            background: self.engine.background,
            selected: None,
            dirty: s.recovered || s.source != s.saved,
            path: None,
            active_point: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Input::{Down, Drag, Key, ShiftKey, Up};
    const OPEN: Input = ShiftKey(88);
    fn scene() -> crate::Scene {
        crate::Scene::parse(include_bytes!("../../../examples/swell.json")).unwrap()
    }
    #[test]
    fn jump_keys() {
        let mut src = scene();
        let m = src.objects[2].motion.as_mut().unwrap();
        m.playing = false;
        m.period_ms = 100;
        m.delta.x = 2;
        m.weights = vec![1, 3];
        m.opacity_keys = vec![[1, 10], [246, 50], [999, 90]];
        m.rotation_keys = vec![[501, 45], [756, 30]];
        let mut s = Studio::new(src.clone()).unwrap();
        s.selected = Some(2);
        s.update(&[OPEN], 0);
        for (key, expected) in [
            (Key(9), 25),
            (Key(9), 50),
            (Key(9), 76),
            (Key(9), 99),
            (Key(9), 0),
            (ShiftKey(9), 99),
            (ShiftKey(9), 76),
        ] {
            s.update(&[key], 0);
            assert_eq!(s.overview.as_ref().unwrap().ms, expected);
        }
        assert!(s.source == src && s.undo.is_empty());
        let m = src.objects[2].motion.as_mut().unwrap();
        m.period_ms = 3_600_000;
        assert_eq!(step_key(m, 0, true), 3_596_400);
        assert_eq!(step_key(m, 1, false), 3600);
    }
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    #[test]
    #[ignore = "requires a graphics adapter"]
    fn track_pixels() {
        let mut s = Studio::new(scene()).unwrap();
        s.selected = Some(2);
        let mut gpu = vetorim_render::gpu::Offscreen::new().unwrap();
        for (input, x) in [(OPEN, 150), (Key(9), 500)] {
            let f = s.update(&[input], 0);
            let pixels = gpu.draw(f.background, &f.figures).unwrap();
            let sample = |x: usize, y: usize| {
                let start = 4 * (900 * y + x);
                &pixels[start..start + 4]
            };
            assert_eq!(sample(x, 471), [255, 255, 255, 255]);
            assert_eq!(sample(504, 500), [165, 224, 103, 255]);
            assert_eq!(sample(600, 420), [48, 28, 16, 255]);
        }
    }
    #[test]
    fn local_tracks_scrub_and_close() {
        let mut source = scene();
        let m = source.objects[2].motion.as_mut().unwrap();
        m.delta.x = 100;
        m.weights = vec![1, 3];
        m.opacity_keys = vec![[500, 40]];
        m.rotation_keys = vec![[750, 90]];
        m.playing = false;
        let mut s = Studio::new(source.clone()).unwrap();
        s.selected = Some(2);
        let f = s.update(&[OPEN, Down(Point { x: 500, y: 420 })], 200);
        assert!(f.status.contains("1000 / 2000") && !f.dirty);
        for (x, y) in [(325, 380), (500, 420), (675, 460), (500, 500)] {
            assert!(
                f.figures
                    .iter()
                    .any(|v| v.pos == Point { x: x - 5, y: y - 5 } && v.size.x == 11)
            );
        }
        assert_eq!(f.figures[2].alpha, 102);
        assert!(f.figures[2].shape != source.objects[2].shape);
        assert_eq!(s.engine.elapsed_ms(), 0);
        assert!(s.can_switch().is_err());
        assert_eq!(crate::menus::workspace(&s).mode, "Tracks");
        let f = s.update(
            &[
                Drag(Point { x: i32::MAX, y: 0 }),
                Up,
                Drag(Point::default()),
            ],
            0,
        );
        assert!(f.status.contains("1999 / 2000"));
        s.update(&[Key(36), Input::Arrow(Arrow::Right)], 0);
        assert_eq!(s.overview.as_ref().unwrap().ms, 1);
        s.update(&[Key(27), Key(46)], 0);
        assert!(
            s.overview.is_none()
                && s.source == source
                && s.undo.is_empty()
                && s.selected == Some(2)
                && !s.preview
        );
    }
    #[test]
    fn static_long_name_and_guarded_entry() {
        let mut source = scene();
        source.objects[0].id = "long_layer_name_for_track_test".into();
        let mut s = Studio::new(source.clone()).unwrap();
        s.selected = None;
        s.update(&[OPEN, Key(88)], 0);
        assert!(s.overview.is_none() && s.source == source);
        s.selected = Some(0);
        s.targeting = true;
        s.update(&[OPEN, Key(46)], 0);
        assert!(s.overview.is_none() && s.source == source);
        s.targeting = false;
        s.recovered = true;
        let f = s.update(&[OPEN, Key(46), Input::Undo, Key(32)], 0);
        assert!(f.dirty && f.status.contains("Static layer") && f.status.len() < 80);
        assert_eq!(
            f.figures
                .iter()
                .filter(|v| matches!(&v.shape,Shape::Text(t) if t.as_str()=="NO KEYS"))
                .count(),
            4
        );
        assert!(s.recovery_warning("denied").contains("Esc"));
        s.update(&[OPEN, Key(46)], 0);
        assert!(s.overview.is_none() && s.source == source && !s.preview);
    }
}
