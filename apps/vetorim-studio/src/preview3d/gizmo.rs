//! Screen-space handles anchored to a projected column. Each gesture freezes
//! its camera basis and reads total displacement, independent of event cadence.
use super::{
    Camera3D, Figure, Point, Props, Transform3D, Vector3,
    inspector::{rect, text},
};
use vetorim_render::three_d::polygon;

const AXES: [u32; 3] = [0xff6e65, 0x66f3af, 0x52c6ff];
const GOLD: u32 = 0xffcc55;
const INK: u32 = 0x0a1225;
const RADIUS: f32 = 68.;
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) enum Tool {
    #[default]
    Move,
    Size,
    Turn,
}
#[derive(Clone, Copy)]
struct Axis {
    dir: [f32; 2],
    rate: f32,
    tip: Point,
}
#[derive(Clone, Copy)]
pub(super) struct Handles {
    origin: Point,
    axes: [Option<Axis>; 3],
}
#[derive(Clone, Copy)]
pub(super) struct Drag {
    pub layer: usize,
    pub before: Props,
    start: Point,
    origin: Point,
    field: usize,
    axis: Option<Axis>,
    snap: bool,
}
fn offset(p: Point, [x, y]: [f32; 2], len: f32) -> Point {
    Point {
        x: p.x + (x * len).round() as i32,
        y: p.y + (y * len).round() as i32,
    }
}
fn delta(p: Point, q: Point) -> [f32; 2] {
    [p.x as f32 - q.x as f32, p.y as f32 - q.y as f32]
}
fn length([x, y]: [f32; 2]) -> f32 {
    x.hypot(y)
}
fn line(f: &mut Vec<Figure>, a: Point, b: Point, width: f32, rgb: u32) {
    let d = delta(b, a);
    let n = length(d);
    if n < 1. {
        return;
    }
    let normal = [-d[1] / n, d[0] / n];
    if let Some(shape) = polygon(
        &[
            offset(a, normal, width),
            offset(b, normal, width),
            offset(b, normal, -width),
            offset(a, normal, -width),
        ],
        rgb,
    ) {
        f.push(shape);
    }
}
pub(super) fn grid(f: &mut Vec<Figure>, camera: &Camera3D) {
    for i in -10..=10 {
        let k = (i * 40) as f32;
        for (a, b) in [
            (Vector3::new(k, 0., -400.), Vector3::new(k, 0., 400.)),
            (Vector3::new(-400., 0., k), Vector3::new(400., 0., k)),
        ] {
            if let (Some(start), Some(end)) = (camera.project(a), camera.project(b)) {
                line(
                    f,
                    start,
                    end,
                    0.75,
                    if i == 0 { 0x375477 } else { 0x1d304e },
                );
            }
        }
    }
}
impl Handles {
    pub fn new(camera: &Camera3D, t: Transform3D, tool: Tool) -> Option<Self> {
        let center = t.position;
        let origin = camera.project(center)?;
        if !(0..900).contains(&origin.x) || !(54..485).contains(&origin.y) {
            return None;
        }
        let (s, c) = if tool == Tool::Size {
            t.rotation.y.sin_cos()
        } else {
            (0., 1.)
        };
        let basis = [
            Vector3::new(c, 0., -s),
            Vector3::new(0., 1., 0.),
            Vector3::new(s, 0., c),
        ];
        let mut axes: [Option<Axis>; 3] = [None; 3];
        for (i, unit) in basis.into_iter().enumerate() {
            let Some(end) = camera.project(center + unit * 32.) else {
                continue;
            };
            let d = delta(end, origin);
            let n = length(d);
            if n < 3. {
                continue;
            }
            let dir = [d[0] / n, d[1] / n];
            let mut tip = offset(origin, dir, 80.);
            // Separate axes that nearly coincide from a shallow view.
            if axes
                .iter()
                .flatten()
                .any(|a| length(delta(tip, a.tip)) < 32.)
            {
                tip = offset(origin, dir, 44.);
            }
            axes[i] = Some(Axis {
                dir,
                rate: 32. / n,
                tip,
            });
        }
        Some(Self { origin, axes })
    }
    pub fn begin(
        self,
        p: Point,
        layer: usize,
        before: Props,
        tool: Tool,
        snap: bool,
    ) -> Option<Drag> {
        let mut drag = Drag {
            layer,
            before,
            start: p,
            origin: self.origin,
            field: 6,
            axis: None,
            snap,
        };
        if tool == Tool::Turn {
            return ((length(delta(p, self.origin)) - RADIUS).abs() <= 11.).then_some(drag);
        }
        // Prefer a tip over the shaft of a longer axis.
        for tips in [true, false] {
            for (i, a) in self.axes.into_iter().enumerate().rev() {
                let Some(a) = a else { continue };
                let [dx, dy] = delta(p, self.origin);
                let [x, y] = a.dir;
                let along = dx * x + dy * y;
                let hit = if tips {
                    length(delta(p, a.tip)) <= 14.
                } else {
                    along >= 14.
                        && along <= length(delta(a.tip, self.origin))
                        && (dx * y - dy * x).abs() <= 5.
                };
                if hit {
                    drag.field = i + if tool == Tool::Size { 3 } else { 0 };
                    drag.axis = Some(a);
                    return Some(drag);
                }
            }
        }
        None
    }
    pub fn draw(self, f: &mut Vec<Figure>, tool: Tool, yaw: i32) {
        let o = self.origin;
        if tool == Tool::Turn {
            let point = |angle: f32| offset(o, [angle.sin(), -angle.cos()], RADIUS);
            for i in 0..48 {
                let angle = std::f32::consts::TAU / 48.;
                line(
                    f,
                    point(i as f32 * angle),
                    point((i + 1) as f32 * angle),
                    2.,
                    GOLD,
                );
            }
            let knob = point((yaw as f32).to_radians());
            line(f, o, knob, 1., GOLD);
            rect(f, knob.x - 6, knob.y - 6, 12, 12, 0xffffff);
        } else {
            for (i, axis) in self.axes.into_iter().enumerate() {
                let Some(a) = axis else { continue };
                let color = AXES[i];
                let tip = a.tip;
                line(f, o, tip, 3., INK);
                line(f, o, tip, 2., color);
                if tool == Tool::Size {
                    rect(f, tip.x - 9, tip.y - 9, 18, 18, INK);
                    rect(f, tip.x - 6, tip.y - 6, 12, 12, color);
                } else {
                    let normal = [-a.dir[1], a.dir[0]];
                    let base = offset(tip, a.dir, -10.);
                    if let Some(head) = polygon(
                        &[
                            offset(tip, a.dir, 9.),
                            offset(base, normal, 9.),
                            offset(base, normal, -9.),
                        ],
                        color,
                    ) {
                        f.push(head);
                    }
                }
                let label = offset(tip, a.dir, 22.);
                rect(f, label.x - 9, label.y - 10, 18, 20, INK);
                text(
                    f,
                    label.x - 5,
                    label.y - 7,
                    if tool == Tool::Move {
                        ["X", "Y", "Z"][i]
                    } else {
                        ["W", "H", "D"][i]
                    },
                    color,
                );
            }
        }
        rect(f, o.x - 5, o.y - 5, 10, 10, INK);
        rect(f, o.x - 3, o.y - 3, 6, 6, 0xffffff);
    }
}
impl Drag {
    pub fn changed(self, p: Point, current: Props) -> Props {
        let mut next = self.before;
        let base = self.before.0[self.field];
        let value = if let Some(a) = self.axis {
            let [x, y] = delta(p, self.start);
            let factor = if matches!(self.field, 3 | 5) { 2. } else { 1. };
            let diff = (a.dir[0] * x + a.dir[1] * y) * a.rate * factor;
            let step = if self.snap { 8. } else { 1. };
            base + (diff.clamp(-30000., 30000.) / step).round() as i32 * step as i32
        } else {
            let [x, y] = delta(p, self.origin);
            if x.hypot(y) < 8. {
                return current;
            }
            let [sx, sy] = delta(self.start, self.origin);
            let diff = (x.atan2(-y) - sx.atan2(-sy)).to_degrees();
            let step = if self.snap { 5. } else { 1. };
            let degrees = (diff / step).round() as i32 * step as i32;
            // Preserve the signed endpoint when the pointer crosses the angle seam.
            if degrees % 360 == 0 {
                return self.before;
            }
            let angle = base + degrees;
            if (-180..=180).contains(&angle) {
                angle
            } else {
                (angle + 180).rem_euclid(360) - 180
            }
        };
        next.assign(self.field, value);
        next
    }
}
const BUTTONS: [(i32, i32, &str); 4] = [
    (302, 116, "1 MOVE"),
    (426, 116, "2 SIZE"),
    (550, 116, "3 TURN"),
    (674, 208, "G GRID + SNAP"),
];
pub fn button(p: Point) -> Option<usize> {
    (9..45)
        .contains(&p.y)
        .then(|| {
            BUTTONS
                .iter()
                .position(|&(x, w, _)| (x..x + w).contains(&p.x))
        })
        .flatten()
}
pub fn toolbar(f: &mut Vec<Figure>, tool: Tool, snap: bool) {
    for (i, (x, w, title)) in BUTTONS.into_iter().enumerate() {
        let active = if i == 3 { snap } else { tool as usize == i };
        rect(f, x, 9, w, 36, if active { 0x6ffadb } else { 0x243852 });
        text(
            f,
            x + (w - title.len() as i32 * 12) / 2,
            20,
            title,
            if active { INK } else { 0xe4effc },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Input, Preview, model};
    use super::*;
    use std::path::PathBuf;

    fn paths() -> (PathBuf, PathBuf) {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        (root.join("spires.json"), root.join("spires.vts"))
    }
    fn send(p: &mut Preview, inputs: &[Input]) {
        let (drawing, script) = paths();
        p.update(inputs, 0, &drawing, &script);
    }
    fn selected() -> Preview {
        let (drawing, script) = paths();
        let mut p = Preview::open(&drawing, &script).unwrap();
        send(&mut p, &[Input::Down(Point { x: 450, y: 264 }), Input::Up]);
        assert_eq!(p.ids[p.selected.unwrap()], "probe");
        p
    }
    fn handles(p: &Preview) -> Handles {
        let (scene, layers) = model(&p.engine, &p.props, p.selected).unwrap();
        p.handles(&scene, &layers).unwrap()
    }

    #[test]
    fn six_handles_change_one_field_and_coalesce_samples() {
        for field in 0..6 {
            let mut p = selected();
            let i = p.selected.unwrap();
            p.props[i].0[6] = 35;
            send(
                &mut p,
                &[Input::Key(68), Input::Key(if field < 3 { 49 } else { 50 })],
            );
            let before = p.props.clone();
            let a = handles(&p).axes[field % 3].unwrap();
            let end = offset(a.tip, a.dir, 29.);
            send(&mut p, &[Input::Down(a.tip)]);
            for n in -60..30 {
                send(
                    &mut p,
                    &[Input::Drag(offset(a.tip, a.dir, n as f32)), Input::Key(65)],
                );
            }
            assert!(p.undo.is_empty());
            assert_eq!(p.yaw, 0.48 + 0.12);
            send(&mut p, &[Input::Up, Input::Drag(a.tip)]);
            let after = p.props.clone();
            let change = after[i].0[field] - before[i].0[field];
            assert!(change > 0 && change % 8 == 0);
            let mut expected = before.clone();
            expected[i].0[field] += change;
            assert_eq!(expected, after);
            assert_eq!(p.undo.len(), 1);
            send(&mut p, &[Input::Undo]);
            assert_eq!(p.props, before);
            send(&mut p, &[Input::Redo]);
            assert_eq!(p.props, after);
            send(
                &mut p,
                &[Input::Undo, Input::Down(a.tip), Input::Drag(end), Input::Up],
            );
            assert_eq!(p.props, after);
            assert!(p.redo.is_empty());
        }
    }
    #[test]
    fn toolbar_ring_and_snap() {
        let mut p = selected();
        let i = p.selected.unwrap();
        let o = handles(&p).origin;
        send(&mut p, &[Input::Down(Point { x: 600, y: 22 }), Input::Up]);
        assert_eq!(p.tool, Tool::Turn);
        assert!(p.frame().figures.len() <= 512);
        let top = offset(o, [0., -1.], RADIUS);
        let right = offset(o, [1., 0.], RADIUS);
        send(&mut p, &[Input::Down(top), Input::Drag(right), Input::Up]);
        assert_eq!(p.props[i].0[6], 90);
        send(
            &mut p,
            &[
                Input::Down(right),
                Input::Drag(offset(o, [-1., 1.], 48.)),
                Input::Up,
            ],
        );
        assert_eq!(p.props[i].0[6], -135);
        let with_grid = p.frame().figures.len();
        send(&mut p, &[Input::Down(Point { x: 800, y: 25 }), Input::Up]);
        assert!(!p.snap);
        assert!(p.frame().figures.len() < with_grid);
        send(
            &mut p,
            &[
                Input::Down(top),
                Input::Drag(Point {
                    x: top.x + 2,
                    ..top
                }),
                Input::Up,
            ],
        );
        assert_eq!(p.props[i].0[6], -133);
    }
    #[test]
    fn cancelled_or_stationary_drag_keeps_redo_and_ignores_late_motion() {
        let mut p = selected();
        send(&mut p, &[Input::Key(69), Input::Undo, Input::Key(50)]);
        let a = handles(&p).axes[1].unwrap();
        let far = Point { x: 0, y: i32::MAX };
        send(&mut p, &[Input::Down(a.tip), Input::Drag(far)]);
        assert_eq!(p.props[p.selected.unwrap()].0[4], 1);
        send(
            &mut p,
            &[
                Input::Key(27),
                Input::Drag(far),
                Input::Up,
                Input::Down(a.tip),
                Input::Up,
            ],
        );
        assert_eq!(p.props, p.defaults);
        assert!(p.undo.is_empty());
        assert_eq!(p.redo.len(), 1);
    }
    #[test]
    fn undo_during_motion_cancels_only_the_drag_and_keeps_redo() {
        let mut p = selected();
        send(
            &mut p,
            &[Input::Key(69), Input::Key(69), Input::Undo, Input::Key(50)],
        );
        let before = p.props.clone();
        let tip = handles(&p).axes[1].unwrap().tip;
        let far = Point {
            x: tip.x,
            y: tip.y + 200,
        };
        send(&mut p, &[Input::Down(tip), Input::Drag(far)]);
        assert_ne!(p.props, before);
        send(&mut p, &[Input::Undo, Input::Drag(far), Input::Up]);
        assert_eq!(p.props, before);
        assert!(p.drag.is_none());
        assert_eq!((p.undo.len(), p.redo.len()), (1, 1));
        send(&mut p, &[Input::Redo]);
        assert_eq!(
            p.props[p.selected.unwrap()].0[5],
            before[p.selected.unwrap()].0[5] + 8
        );
    }

    #[test]
    fn substep_crossing_at_signed_half_turn_preserves_redo() {
        for sign in [-1, 1] {
            let mut p = selected();
            let i = p.selected.unwrap();
            p.props[i].0[6] = sign * 180;
            send(&mut p, &[Input::Key(51), Input::Key(69), Input::Undo]);
            let o = handles(&p).origin;
            let start = Point {
                x: o.x + sign,
                y: o.y + 68,
            };
            let end = Point {
                x: o.x - sign,
                ..start
            };
            send(&mut p, &[Input::Down(start), Input::Drag(end), Input::Up]);
            assert_eq!(p.props[i].0[6], sign * 180);
            assert!(p.undo.is_empty());
            assert_eq!(p.redo.len(), 1);
            send(
                &mut p,
                &[
                    Input::Down(start),
                    Input::Drag(offset(o, [1., 0.], RADIUS)),
                    Input::Drag(o),
                    Input::Up,
                ],
            );
            assert_eq!(p.props[i].0[6], 90);
        }
    }
    #[cfg(windows)]
    #[test]
    fn capture_loss_without_release_ends_gesture() {
        let mut p = selected();
        let (drawing, script) = paths();
        let a = handles(&p).axes[0].unwrap();
        let mut active = Vec::new();
        vetorim_render::exercise_capture_loss(a.tip, Point { x: 490, y: 22 }, 0, |inputs, _| {
            let frame = p.tick(inputs, 0, &drawing, &script);
            active.push(p.drag.is_some());
            if active.len() == 1 {
                send(&mut p, &[Input::Drag(offset(a.tip, a.dir, 24.))]);
            }
            frame
        })
        .unwrap();
        assert_eq!(active, [true, false, false, false]);
        assert_eq!(p.undo.len(), 1);
        assert_eq!(p.tool, Tool::Size);
        send(&mut p, &[Input::Undo]);
        assert_eq!(p.props, p.defaults);
    }
}
