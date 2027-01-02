//! Ember Run. An experimental downhill course projected onto the Vetorim stage.
use vetorim_core::{Arrow, ClosedPath, Gradient, GradientAxis, Knot, Point, Shape};
use vetorim_render::{Figure, Frame, Input};

const FINISH: f32 = 720.;
const STEP: f32 = 0.01;
const INK: u32 = 0x122640;
const FIRE: u32 = 0xff5933;
const ICE: u32 = 0xeaffff;

fn center(z: f32) -> f32 {
    4.5 * (z * 0.045).sin()
}
fn ground(x: f32, z: f32) -> f32 {
    let bank = (x - center(z)).abs();
    -0.24 * z
        + 1.1 * (z * 0.09).sin()
        + 0.35 * (z * 0.23).sin()
        + 0.006 * bank.min(11.).powi(2)
        + (bank - 11.).max(0.) * 0.15
}

fn rock(i: i32) -> (f32, f32) {
    let z = 32. * i as f32;
    (center(z) + ((i * 7) % 11 - 5) as f32, z)
}

#[derive(Default, PartialEq, Debug, Clone, Copy)]
enum Mode {
    #[default]
    Ready,
    Running,
    Paused,
    Finished,
}

#[derive(Default)]
struct Run {
    mode: Mode,
    x: f32,
    z: f32,
    speed: f32,
    target: f32,
    yaw: f32,
    height: f32,
    lift: f32,
    ticks: u32,
    remainder: u64,
    brake: u32,
    crash: u32,
    hits: u32,
}
impl Run {
    fn tick(&mut self) {
        self.ticks += 1;
        self.crash = self.crash.saturating_sub(1);
        let slope = ground(self.x, self.z) - ground(self.x, self.z + 1.);
        let accel = if self.brake > 0 {
            -17.
        } else if (self.x - center(self.z)).abs() > 7. && self.height == 0. {
            -10.
        } else {
            3. + 11. * slope - 0.006 * self.speed * self.speed
        };
        self.brake = self.brake.saturating_sub(1);
        self.speed = (self.speed + STEP * accel).clamp(4., 35.);
        let steering = (self.target - self.x).clamp(-1., 1.);
        // Blend steering with a short look ahead along the course.
        let bend = (center(self.z + 12.) - center(self.z)) / 12.;
        let heading = 0.105 * steering + 0.42 * bend;
        self.yaw += (heading - self.yaw) * 0.055;
        self.x += (self.target - self.x).clamp(-0.115, 0.115);
        self.z = (self.z + self.speed * STEP).min(FINISH);
        self.lift -= 16. * STEP;
        self.height += self.lift * STEP;
        if self.height <= 0. {
            self.height = 0.;
            self.lift = 0.;
        }
        let i = (self.z / 32.).round() as i32;
        let (x, z) = rock(i);
        if i > 0
            && self.crash == 0
            && self.height < 1.35
            && (self.z - z).abs() < 0.9
            && (self.x - x).abs() < 1.25
        {
            self.speed *= 0.32;
            self.crash = 65;
            self.hits += 1;
        }
        if self.z >= FINISH {
            self.mode = Mode::Finished;
        }
    }
    fn advance(&mut self, inputs: &[Input], ms: u64) {
        if self.mode == Mode::Running {
            // Bound catch-up after stalls. Charge elapsed time before new input.
            self.remainder += ms.min(250);
            while self.remainder >= 10 && self.mode == Mode::Running {
                self.remainder -= 10;
                self.tick();
            }
        }
        for input in inputs {
            match *input {
                Input::Key(82) => *self = Self::default(),
                Input::Key(32) => {
                    self.mode = match self.mode {
                        Mode::Running => Mode::Paused,
                        Mode::Finished => Mode::Finished,
                        _ => Mode::Running,
                    }
                }
                Input::Arrow(key) if self.mode == Mode::Running => match key {
                    Arrow::Left => self.target = (self.target - 2.).max(-10.),
                    Arrow::Right => self.target = (self.target + 2.).min(10.),
                    Arrow::Up if self.height == 0. => self.lift = 8.,
                    Arrow::Down => self.brake = 50,
                    _ => {}
                },
                Input::Down(p) | Input::Drag(p) if self.mode == Mode::Running => {
                    self.target = ((p.x as f32 - 450.) / 40.).clamp(-10., 10.);
                }
                _ => {}
            }
        }
    }
}

// Camera-space faces must be clipped before the perspective divide.
const NEAR: f32 = 4.;
const FOCAL: f32 = 520.;

#[derive(Clone, Copy, Debug)]
struct Eye {
    right: f32,
    up: f32,
    depth: f32,
}
impl Eye {
    fn crossing(self, other: Self) -> Self {
        let t = (NEAR - self.depth) / (other.depth - self.depth);
        Self {
            right: self.right + t * (other.right - self.right),
            up: self.up + t * (other.up - self.up),
            depth: NEAR,
        }
    }

    fn screen(self) -> Point {
        debug_assert!(self.depth >= NEAR);
        let scale = FOCAL / self.depth;
        Point {
            x: (450. + scale * self.right).round() as i32,
            y: (270. - scale * self.up).round() as i32,
        }
    }
}

fn clipped(face: &[Eye]) -> Vec<Point> {
    let mut outline = Vec::with_capacity(face.len() + 2);
    let Some(&last) = face.last() else {
        return outline;
    };
    let mut previous = last;
    for &vertex in face {
        if (previous.depth < NEAR) != (vertex.depth < NEAR) {
            outline.push(previous.crossing(vertex).screen());
        }
        if vertex.depth >= NEAR {
            outline.push(vertex.screen());
        }
        previous = vertex;
    }
    // Rounding can merge consecutive corners at the clipping boundary.
    outline.dedup();
    if outline.len() > 1 && outline.first() == outline.last() {
        outline.pop();
    }
    outline
}

struct Camera {
    x: f32,
    y: f32,
    z: f32,
    sin: f32,
    cos: f32,
}
impl Camera {
    fn follow(run: &Run) -> Self {
        let (sin, cos) = run.yaw.sin_cos();
        Self {
            x: run.x - 8. * sin,
            y: ground(run.x, run.z) + 5.8 + run.height * 0.25,
            z: run.z - 8. * cos,
            sin,
            cos,
        }
    }
    fn project(&self, x: f32, y: f32, z: f32) -> Eye {
        let (dx, up, dz) = (x - self.x, y - self.y, z - self.z);
        let forward = dz * self.cos + dx * self.sin;
        let (s, c) = 0.42_f32.sin_cos();
        Eye {
            right: dx * self.cos - dz * self.sin,
            up: up * c + forward * s,
            depth: forward * c - up * s,
        }
    }
    fn surface(&self, x: f32, z: f32) -> Eye {
        self.project(x, ground(x, z), z)
    }
}

#[derive(Default)]
struct Canvas(Vec<Figure>);
impl Canvas {
    fn shape(&mut self, shape: Shape, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        self.0.push(Figure {
            shape,
            pos: Point { x, y },
            size: Point { x: w, y: h },
            rgb,
            alpha: 255,
            gradient: None,
            transform: None,
        });
    }
    fn poly(&mut self, points: &[Point], color: u32) {
        let (mut left, mut right, mut top, mut bottom) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
        for p in points {
            left = left.min(p.x);
            right = right.max(p.x);
            top = top.min(p.y);
            bottom = bottom.max(p.y);
        }
        let (w, h) = (right - left, bottom - top);
        if w == 0 || h == 0 || right < 0 || bottom < 0 || left >= 900 || top >= 540 {
            return;
        }
        let knots = points
            .iter()
            .map(|p| {
                Knot::corner(Point {
                    x: (p.x - left) * 10000 / w,
                    y: (p.y - top) * 10000 / h,
                })
            })
            .collect();
        if let Ok(path) = ClosedPath::new(knots) {
            self.shape(Shape::Path(path), left, top, w, h, color);
        }
    }
    fn text(&mut self, x: i32, y: i32, scale: i32, msg: &str, color: u32) {
        self.shape(
            Shape::Text(msg.to_owned().try_into().unwrap()),
            x,
            y,
            (6 * msg.len() as i32 - 1) * scale,
            7 * scale,
            color,
        );
    }
    fn face(&mut self, corners: &[Eye], color: u32) {
        let points = clipped(corners);
        if points.len() >= 3 {
            self.poly(&points, color);
        }
    }
    fn sky(&mut self, yaw: f32) {
        let offset = (FOCAL * yaw.tan()).round() as i32;
        self.shape(Shape::Rect, 0, 0, 900, 230, 0x4387ad);
        self.0.last_mut().unwrap().gradient = Some(Gradient {
            axis: GradientAxis::Vertical,
            end: 0xffd8a4,
        });
        self.shape(Shape::Ellipse, 620 - offset, 65, 106, 106, 0xffefba);
        for row in 0_i32..2 {
            for j in -1..10 {
                let x = j * 110 + row * 31 - offset;
                let y = 58 + (j * 37 + row * 67).rem_euclid(76) + row * 40;
                let (a, b) = if row == 0 {
                    (0xb4c6d5, 0x809bb7)
                } else {
                    (0x718fa7, 0x46647f)
                };
                let peak = Point { x, y };
                let mid = Point { x: x + 26, y: 228 };
                self.poly(&[peak, Point { x: x - 168, y: 228 }, mid], b);
                self.poly(&[peak, mid, Point { x: x + 172, y: 228 }], a);
                self.poly(
                    &[
                        peak,
                        Point {
                            x: x - 35,
                            y: y + (228 - y) / 5,
                        },
                        Point {
                            x: x + 6,
                            y: y + 15,
                        },
                        Point {
                            x: x + 44,
                            y: y + (228 - y) / 4,
                        },
                    ],
                    ICE,
                );
            }
        }
    }
    fn course(&mut self, run: &Run, c: &Camera) {
        let near = (run.z / 4.).floor() as i32;
        for i in (near - 2..near + 21).rev() {
            let z = 4. * i as f32;
            let strip = |a: f32, b: f32| {
                let p = |offset: f32, d: f32| c.surface(center(d) + offset, d);
                [p(a, z), p(b, z), p(b, z + 4.), p(a, z + 4.)]
            };
            let snow = if i % 2 == 0 { 0xd6eef5 } else { 0xe0f4f6 };
            for (a, b, color) in [
                (-36., -11., 0x9dc2da),
                (-11., -7., 0xb8dae9),
                (-7., 0., snow),
                (0., 7., snow),
                (7., 11., 0xc5e5ee),
                (11., 36., 0xaed1e4),
            ] {
                self.face(&strip(a, b), color);
            }
            // Each strip owns the upright objects at its near edge. Insert the
            // sled between strips so a passed obstacle can enter the foreground.
            if i == (run.z / 4.).ceil() as i32 - 1 {
                self.sled(run, c);
            }
            for side in [-1., 1.] {
                if i % 2 == 0 {
                    self.face(&strip(side * 6.8, side * 7.), 0x42a2b5);
                }
                if i % 6 == 3 && z < FINISH {
                    let x = center(z) + side * 7.;
                    let y = ground(x, z);
                    let p = |dx, dy| c.project(x + side * dx, y + dy, z);
                    self.face(&[p(0., 0.), p(0.12, 0.), p(0.12, 2.8), p(0., 2.8)], INK);
                    self.face(&[p(0., 2.8), p(1.6, 2.48), p(0., 1.92)], FIRE);
                    self.face(&[p(0., 2.46), p(1.25, 2.39), p(0., 2.29)], ICE);
                }
                if i % 2 == 0 {
                    let x = center(z) + side * (12. + (i * 17).rem_euclid(6) as f32);
                    let y = ground(x, z);
                    let p = |dx, dy| c.project(x + dx, y + dy, z);
                    let h = 4.5 + (i * 11).rem_euclid(4) as f32;
                    self.face(
                        &[p(0., 0.), p(-4., 0.), c.surface(x - 7., z - 2.)],
                        0x87aec8,
                    );
                    for (base, w) in [(0., 1.95), (1.65, 1.52), (3., 1.)] {
                        let tip = p(0., h + base * 0.44);
                        self.face(&[tip, p(-w, base), p(0., base + 0.35)], 0x163954);
                        self.face(&[tip, p(w, base), p(0., base + 0.35)], 0x246579);
                    }
                }
            }
            if i > 0 && i % 8 == 0 && z < FINISH {
                let (x, _) = rock(i / 8);
                let y = ground(x, z);
                let p = |dx, dy| c.project(x + dx, y + dy, z);
                self.face(
                    &[p(-1., 0.), p(1., 0.), c.surface(x - 3., z - 1.)],
                    0x92b9d2,
                );
                self.face(&[p(-1., 0.), p(-0.55, 1.1), p(0.4, 1.35), p(1., 0.)], INK);
                self.face(
                    &[p(-0.55, 1.1), p(0.4, 1.35), p(1., 0.), p(0.1, 0.4)],
                    0x465a76,
                );
                self.face(
                    &[p(-0.77, 0.6), p(0.75, 0.6), p(0.65, 0.84), p(-0.67, 0.84)],
                    FIRE,
                );
            }
            if z == FINISH {
                let p = |x, y| c.project(x, ground(0., z) + y, z);
                for x in [-11., 11.] {
                    self.face(&[p(x, 0.), p(x + 0.4, 0.), p(x + 0.4, 6.), p(x, 6.)], INK);
                }
                self.face(&[p(-11., 5.), p(11., 5.), p(11., 6.), p(-11., 6.)], FIRE);
            }
        }
    }
    fn sled(&mut self, run: &Run, c: &Camera) {
        let (x, z) = (run.x, run.z);
        let floor = ground(x, z);
        let lean = (run.target - x).clamp(-1., 1.);
        let p = |dx: f32, dy: f32, dz: f32| {
            c.project(
                x + dx + lean * dz * 0.12,
                floor + 0.49 + run.height + dy - 0.24 * dz - lean * dx * 0.26,
                z + dz,
            )
        };
        self.face(
            &[
                c.surface(x - 1.48, z - 0.72),
                c.surface(x, z + 1.82),
                c.surface(x + 1.48, z - 0.72),
                c.surface(x, z - 1.36),
            ],
            0x799fb9,
        );
        let nose = p(0., 0., 1.95);
        for side in [-1., 1.] {
            let tip = p(1.48 * side, 0.16, -0.92);
            let tail = p(0.39 * side, 0., -1.);
            self.face(&[nose, tip, tail], if side > 0. { 0xff9040 } else { FIRE });
            self.face(&[tip, tail, p(side, -0.15, -0.88)], INK);
            self.face(
                &[tip, p(side, 0.22, -0.2), p(1.35 * side, 0.74, -0.91)],
                INK,
            );
            if run.speed > 2. {
                let flame = p(side * 0.68, -0.05, -1. - run.speed * 0.049);
                self.face(
                    &[p(side * 0.5, 0., -0.96), flame, p(side * 0.85, 0., -0.96)],
                    0x13dcec,
                );
            }
        }
        self.face(
            &[
                nose,
                p(-0.48, 0.18, -0.85),
                p(0., 0.08, -1.35),
                p(0.48, 0.18, -0.85),
            ],
            INK,
        );
        self.face(
            &[
                p(0., 0.34, 0.88),
                p(-0.32, 0.39, -0.45),
                p(0., 0.64, -0.43),
                p(0.32, 0.39, -0.45),
            ],
            0x66edfb,
        );
        self.face(
            &[
                p(-0.32, 0.39, -0.45),
                p(0., 0.64, -0.43),
                p(0.32, 0.39, -0.45),
                p(0., 0.15, -1.),
            ],
            0x15547b,
        );
    }
    fn hud(&mut self, r: &Run) {
        self.shape(Shape::Rect, 0, 0, 900, 5, INK);
        if r.z > 0. {
            self.shape(
                Shape::Rect,
                0,
                0,
                ((r.z / FINISH * 900.) as i32).max(1),
                5,
                FIRE,
            );
        }
        self.shape(Shape::Rect, 20, 22, 167, 52, INK);
        self.shape(Shape::Rect, 20, 22, 6, 52, FIRE);
        self.text(
            38,
            38,
            3,
            &format!("{:03} KM/H", (r.speed * 3.6) as i32),
            ICE,
        );
        self.shape(Shape::Rect, 692, 22, 188, 52, INK);
        self.text(
            710,
            32,
            2,
            &format!("TIME {:02}.{:02}", r.ticks / 100, r.ticks % 100),
            ICE,
        );
        self.text(
            710,
            53,
            2,
            &format!("LEFT {:03} M", (FINISH - r.z).ceil() as i32),
            0x65edee,
        );
        let message = match r.mode {
            Mode::Ready => Some(("EMBER RUN", "SPACE TO LAUNCH")),
            Mode::Paused => Some(("PAUSED", "SPACE TO RESUME")),
            Mode::Finished => Some(("FINISH", "R TO RESET")),
            Mode::Running => None,
        };
        if let Some((title, hint)) = message {
            self.shape(Shape::Rect, 264, 99, 372, 94, INK);
            self.shape(Shape::Rect, 264, 189, 372, 4, FIRE);
            self.text(450 - (title.len() as i32 * 6 - 1) * 3, 114, 6, title, ICE);
            self.text(450 - (hint.len() as i32 * 6 - 1), 166, 2, hint, 0xff9957);
        } else if r.crash > 0 {
            self.shape(Shape::Rect, 390, 105, 120, 42, FIRE);
            self.text(407, 115, 3, "IMPACT", INK);
        }
        self.shape(Shape::Rect, 0, 506, 900, 34, INK);
        self.text(18, 516, 2, "LEFT RIGHT STEER   UP JUMP   DOWN BRAKE", ICE);
        self.text(619, 516, 2, "SPACE PAUSE   R RESET", 0x77e8ef);
    }
}

fn frame(r: &Run) -> Frame {
    let mut canvas = Canvas::default();
    let camera = Camera::follow(r);
    canvas.sky(r.yaw);
    canvas.course(r, &camera);
    canvas.hud(r);
    Frame {
        dirty: false,
        active_point: None,
        path: None,
        background: 0xffd8a4,
        figures: canvas.0,
        selected: None,
        status: format!("Ember Run    /    {} impacts", r.hits),
    }
}

fn main() -> Result<(), String> {
    let mut run = Run::default();
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    if let Some(path) = std::env::args_os().nth(1) {
        let path = if path == "--turn" {
            let output = std::env::args_os()
                .nth(2)
                .ok_or("Expected a new BMP path")?;
            run.advance(&[Input::Key(32)], 0);
            for _ in 0..11 {
                run.advance(&[], 250);
            }
            run.advance(
                &[
                    Input::Arrow(Arrow::Right),
                    Input::Arrow(Arrow::Right),
                    Input::Arrow(Arrow::Up),
                ],
                0,
            );
            run.advance(&[], 220);
            output
        } else {
            path
        };
        let scene = frame(&run);
        let pixels =
            vetorim_render::gpu::Offscreen::new()?.draw(scene.background, &scene.figures)?;
        return vetorim_render::bitmap::write_new(std::path::Path::new(&path), &pixels);
    }
    vetorim_render::run("Vetorim - Ember Run", move |inputs, ms| {
        run.advance(inputs, ms);
        frame(&run)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn near_plane_cuts_edges_before_projection() {
        let v = |right, up, depth| Eye { right, up, depth };
        let a = v(-2., 0., 2.);
        let b = v(2., 0., 6.);
        let c = v(0., 2., 6.);
        assert!(clipped(&[a, a, a]).is_empty());
        assert_eq!(
            clipped(&[a, b, c]),
            vec![
                Point { x: 320, y: 140 },
                Point { x: 450, y: 270 },
                b.screen(),
                c.screen()
            ]
        );
        let edge = v(0., 0., NEAR);
        assert_eq!(
            clipped(&[edge, b, c]),
            vec![edge.screen(), b.screen(), c.screen()]
        );
        assert_eq!(clipped(&[a, edge, c]).len(), 3);
        assert_eq!(clipped(&[a, v(0., 1., 2.), b]).len(), 3);
    }

    #[test]
    fn yaw_alone_rotates_the_view_around_the_sled() {
        let view = |yaw| {
            let r = Run {
                x: 3.,
                z: 48.,
                height: 1.,
                yaw,
                ..Run::default()
            };
            let camera = Camera::follow(&r);
            let anchor = camera.surface(r.x, r.z).screen();
            assert_eq!(anchor.x, 450);
            let distant = camera.surface(r.x, r.z + 50.).screen();
            (anchor, distant)
        };
        let (anchor, straight) = view(0.);
        let (left_anchor, left) = view(-0.15);
        let (right_anchor, right) = view(0.15);
        assert_eq!((left_anchor, right_anchor), (anchor, anchor));
        assert_eq!(straight.x, 450);
        assert!(left.x > straight.x + 50 && right.x < straight.x - 50);
        assert_eq!(left.x + right.x, 900);
    }

    #[test]
    fn yaw_tracks_steering_without_moving_the_hud() {
        let turn = |key| {
            let mut r = Run {
                mode: Mode::Running,
                ..Run::default()
            };
            r.advance(&[Input::Arrow(key)], 0);
            r.advance(&[], 100);
            let c = Camera::follow(&r);
            assert_eq!(c.surface(r.x, r.z).screen().x, 450);
            let image = frame(&r);
            let bar = &image.figures[image.figures.len() - 3];
            assert_eq!(bar.pos, Point { x: 0, y: 506 });
            assert_eq!(bar.size, Point { x: 900, y: 34 });
            let yaw = r.yaw;
            r.advance(&[Input::Key(32)], 0);
            r.advance(&[], 250);
            assert_eq!(r.yaw, yaw);
            r.advance(&[Input::Key(82)], 0);
            assert_eq!(r.yaw, 0.);
            (yaw, c.surface(0., 50.).screen().x)
        };
        let left = turn(Arrow::Left);
        let right = turn(Arrow::Right);
        assert!(left.0 < 0. && right.0 > 0. && left.1 > right.1);
    }

    #[test]
    fn passing_rock_changes_occlusion_order() {
        let (x, z) = rock(1);
        for delta in [-0.5, 0., 0.5, 1.5] {
            let r = Run {
                mode: Mode::Running,
                x,
                target: x,
                z: z + delta,
                ..Run::default()
            };
            let objects = frame(&r).figures;
            let index = |color| objects.iter().position(|f| f.rgb == color).unwrap();
            let rock = objects.iter().rposition(|f| f.rgb == 0x465a76).unwrap();
            let cockpit = index(0x15547b);
            // Strip 8 supports the first rock. Strip 7 lies closer to the eye.
            let supporting = objects[..rock]
                .iter()
                .rposition(|f| f.rgb == 0xd6eef5)
                .unwrap();
            let closer = objects
                .iter()
                .enumerate()
                .skip(rock + 1)
                .find(|(_, f)| f.rgb == 0xe0f4f6)
                .unwrap()
                .0;
            let base = Camera::follow(&r).surface(x, z).screen();
            for patch in [&objects[supporting], &objects[closer]] {
                assert!(patch.pos.y <= base.y + 4 && patch.pos.y + patch.size.y >= base.y - 4);
            }
            assert_eq!(rock < cockpit, delta <= 0.);
            assert!(objects[rock].pos.x < 450 && objects[rock].pos.x + objects[rock].size.x > 450);
            assert!(
                objects
                    .iter()
                    .skip(rock + 1)
                    .any(|f| matches!(f.shape, Shape::Text(_)))
            );
        }
    }

    #[test]
    fn camera_and_course() {
        let r = Run::default();
        let c = Camera::follow(&r);
        let near = c.surface(1., 0.).screen();
        let far = c.surface(1., 40.).screen();
        assert!(near.x > far.x && near.y > far.y && far.x > 450);
        let mut geometry = vetorim_vector::GeometryCache::default();
        for z in (0..=720).step_by(6) {
            let scene = frame(&Run {
                x: match z % 18 {
                    0 => -10.,
                    6 => 10.,
                    _ => 0.,
                },
                yaw: if z % 12 == 0 { 0.19 } else { -0.19 },
                height: if z % 24 == 0 { 2. } else { 0. },
                z: z as f32,
                ..Run::default()
            });
            assert!(scene.figures.len() > 150);
            geometry.assemble(&scene.figures).unwrap();
            assert!(scene.figures.iter().all(|f| f.size.x > 0 && f.size.y > 0));
        }
    }
    #[test]
    fn controls_pause_and_restart() {
        let mut r = Run::default();
        r.advance(
            &[
                Input::Key(32),
                Input::Arrow(Arrow::Right),
                Input::Arrow(Arrow::Up),
            ],
            1000,
        );
        assert_eq!(r.ticks, 0);
        r.advance(&[Input::Key(32)], 200);
        assert!(r.height > 0. && r.x == 2.);
        r.advance(&[Input::Arrow(Arrow::Left), Input::Key(32)], 200);
        assert_eq!((r.ticks, r.target), (20, 2.));
        r.advance(&[Input::Key(82)], 50);
        assert_eq!((r.mode, r.z, r.ticks, r.height), (Mode::Ready, 0., 0, 0.));
    }
    #[test]
    fn jump_clears_rock_and_brake_slows() {
        let (x, z) = rock(1);
        let start = || Run {
            mode: Mode::Running,
            x,
            target: x,
            z: z - 6.,
            speed: 20.,
            ..Run::default()
        };
        let (mut plain, mut jump, mut brake) = (start(), start(), start());
        jump.advance(&[Input::Arrow(Arrow::Up)], 0);
        brake.advance(&[Input::Arrow(Arrow::Down)], 0);
        for r in [&mut plain, &mut jump, &mut brake] {
            r.advance(&[], 100);
        }
        assert_eq!((plain.hits, brake.hits), (0, 0));
        assert!(brake.speed < plain.speed && brake.z < plain.z);
        for _ in 0..5 {
            for r in [&mut plain, &mut jump] {
                r.advance(&[], 250);
            }
        }
        assert_eq!((plain.hits, jump.hits, jump.height), (1, 0, 0.));
    }
    #[test]
    fn steering_limits_and_snow_drag() {
        let mut r = Run {
            mode: Mode::Running,
            speed: 20.,
            ..Run::default()
        };
        r.advance(&[Input::Down(Point { x: 899, y: 240 })], 0);
        assert_eq!(r.target, 10.);
        r.advance(&[Input::Drag(Point { x: 0, y: 240 })], 0);
        assert_eq!(r.target, -10.);
        r.x = r.target;
        r.advance(&[], 250);
        assert!(r.speed < 20.);
        r.advance(&[Input::Arrow(Arrow::Left)], 0);
        assert_eq!(r.target, -10.);
    }
    #[test]
    fn finish_is_stable_across_frame_rates() {
        let finish = |ms| {
            let mut r = Run::default();
            r.advance(&[Input::Key(32)], 0);
            for _ in 0..20000 {
                r.advance(&[], ms);
                if r.mode == Mode::Finished {
                    break;
                }
            }
            assert_eq!(r.z, FINISH);
            let time = r.ticks;
            r.advance(&[Input::Key(32)], 200);
            assert_eq!(r.ticks, time);
            time
        };
        assert_eq!(finish(16), finish(47));
    }
}
