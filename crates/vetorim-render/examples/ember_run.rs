//! Ember Run. A downhill time trial projected onto the Vetorim stage.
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

const GOLD: u32 = 0xffc13a;
const GEMS: u32 = 22;
struct Level {
    name: &'static str,
    goal: u32,
    seconds: u32,
    shields: u32,
    radius: f32,
    offset: f32,
}
const LEVELS: [Level; 3] = [
    Level {
        name: "01  EASY",
        goal: 6,
        seconds: 60,
        shields: 6,
        radius: 1.95,
        offset: 0.,
    },
    Level {
        name: "02  SPORT",
        goal: 12,
        seconds: 45,
        shields: 4,
        radius: 1.65,
        offset: 2.,
    },
    Level {
        name: "03  EXPERT",
        goal: 18,
        seconds: 35,
        shields: 2,
        radius: 1.35,
        offset: 3.5,
    },
];
impl Level {
    fn gem(&self, index: u32) -> (f32, f32) {
        let z = 16. + 32. * index as f32;
        let side = if index % 4 < 2 { 1. } else { -1. };
        let lane = (center(z) + side * self.offset).clamp(-8., 8.);
        ((lane / 2.).round() * 2., z)
    }
    fn obstacle(&self, index: i32) -> (f32, f32) {
        let (x, z) = rock(index);
        let bias = if index % 2 == 0 {
            self.offset
        } else {
            -self.offset
        };
        ((x + bias).clamp(-9., 9.), z)
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum Loss {
    Time,
    Shields,
    Gems,
}

#[derive(Default, PartialEq, Debug, Clone, Copy)]
enum Mode {
    #[default]
    Ready,
    Running,
    Paused,
    Finished,
    Lost(Loss),
}

#[derive(Default)]
struct Run {
    level: usize,
    records: [u32; 3],
    passed: u32,
    gems: u32,
    points: u32,
    chain: u32,
    flash: u32,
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
    fn course(&self) -> &'static Level {
        &LEVELS[self.level]
    }
    fn reset(&mut self, level: usize) {
        *self = Self {
            level,
            records: self.records,
            ..Self::default()
        };
    }
    fn remaining(&self) -> u32 {
        (self.course().seconds * 100).saturating_sub(self.ticks)
    }
    fn score(&self) -> u32 {
        self.points
            + if self.mode == Mode::Finished {
                self.remaining() + 250 * (self.course().shields - self.hits)
            } else {
                0
            }
    }
    fn collect(&mut self) {
        if self.passed == GEMS {
            return;
        }
        let (x, z) = self.course().gem(self.passed);
        if self.z < z {
            return;
        }
        self.passed += 1;
        if (self.x - x).abs() <= self.course().radius {
            self.gems += 1;
            self.chain += 1;
            self.points += 100 * self.chain.min(5);
            self.flash = 40;
            self.speed = (self.speed + 3.).min(35.);
        } else {
            self.chain = 0;
            self.flash = 0;
        }
    }
    fn outcome(&mut self) {
        if self.hits >= self.course().shields {
            self.mode = Mode::Lost(Loss::Shields);
        } else if self.z >= FINISH {
            if self.gems >= self.course().goal {
                self.mode = Mode::Finished;
                self.records[self.level] = self.records[self.level].max(self.score());
            } else {
                self.mode = Mode::Lost(Loss::Gems);
            }
        } else if self.remaining() == 0 {
            self.mode = Mode::Lost(Loss::Time);
        }
    }
    fn tick(&mut self) {
        self.ticks += 1;
        self.flash = self.flash.saturating_sub(1);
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
        self.collect();
        let (x, z) = self.course().obstacle(i);
        if i > 0
            && self.crash == 0
            && self.height < 1.35
            && (self.z - z).abs() < 0.9
            && (self.x - x).abs() < 1.25
        {
            self.speed *= 0.32;
            self.crash = 65;
            self.hits += 1;
            self.chain = 0;
            self.flash = 0;
        }
        self.outcome();
    }
    fn advance(&mut self, inputs: &[Input], ms: u64) {
        let racing = self.mode == Mode::Running;
        if racing {
            // Bound catch-up after stalls. Charge elapsed time before new input.
            self.remainder += ms.min(250);
            while self.remainder >= 10 && self.mode == Mode::Running {
                self.remainder -= 10;
                self.tick();
            }
        }
        // A pause pressed on the decisive tick must not skip the result screen.
        let just_ended = racing && self.mode != Mode::Running;
        for input in inputs {
            match *input {
                Input::Key(32) if just_ended => continue,
                Input::Key(82) => self.reset(self.level),
                Input::Arrow(Arrow::Left) if self.mode == Mode::Ready => {
                    self.reset((self.level + 2) % 3)
                }
                Input::Arrow(Arrow::Right) if self.mode == Mode::Ready => {
                    self.reset((self.level + 1) % 3)
                }
                Input::Key(32) => {
                    self.mode = match self.mode {
                        Mode::Running => Mode::Paused,
                        Mode::Finished => {
                            self.reset((self.level + 1) % 3);
                            Mode::Ready
                        }
                        Mode::Lost(_) => {
                            self.reset(self.level);
                            Mode::Running
                        }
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
            if i >= 4 && i % 8 == 4 && z < FINISH {
                let index = (i / 8) as u32;
                if index >= run.passed {
                    let (x, _) = run.course().gem(index);
                    let y = ground(x, z);
                    let p = |dx, dy| c.project(x + dx, y + dy, z);
                    let width = run.course().radius;
                    self.face(
                        &[
                            p(-width, 0.08),
                            p(width, 0.08),
                            p(width, 0.17),
                            p(-width, 0.17),
                        ],
                        GOLD,
                    );
                    self.face(
                        &[p(0., 2.45), p(1.03, 1.35), p(0., 0.25), p(-1.03, 1.35)],
                        INK,
                    );
                    self.face(
                        &[p(0., 2.24), p(0.83, 1.35), p(0., 0.45), p(-0.83, 1.35)],
                        GOLD,
                    );
                    self.face(&[p(0., 2.24), p(-0.83, 1.35), p(0., 1.46)], 0xfff8c5);
                    self.face(&[p(0., 0.45), p(0.83, 1.35), p(0., 1.46)], 0xe9761d);
                }
            }
            if i > 0 && i % 8 == 0 && z < FINISH {
                let (x, _) = run.course().obstacle(i / 8);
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
            &format!("TIME {:02}.{:02}", r.remaining() / 100, r.remaining() % 100),
            ICE,
        );
        self.text(
            710,
            53,
            2,
            &format!("LEFT {:03} M", (FINISH - r.z).ceil() as i32),
            0x65edee,
        );
        let course = r.course();
        let health = course.shields.saturating_sub(r.hits);
        self.shape(Shape::Rect, 231, 22, 438, 52, INK);
        self.text(
            247,
            32,
            2,
            &format!("GEMS {:02}/{:02}", r.gems, course.goal),
            GOLD,
        );
        self.text(247, 53, 2, &format!("SCORE {:05}", r.score()), ICE);
        self.text(409, 32, 2, "SHIELD", 0x65edee);
        for i in 0..course.shields {
            self.shape(
                Shape::Rect,
                409 + i as i32 * 16,
                54,
                12,
                10,
                if i < health {
                    if health == 1 { FIRE } else { 0x65edee }
                } else {
                    0x3a4e67
                },
            );
        }
        self.text(523, 32, 2, course.name, ICE);
        self.text(
            523,
            53,
            2,
            &format!("BEST {:05}", r.records[r.level]),
            0x9fbacc,
        );
        let center_text = |canvas: &mut Self, y, scale, msg: &str, color| {
            canvas.text(
                450 - (6 * msg.len() as i32 - 1) * scale / 2,
                y,
                scale,
                msg,
                color,
            );
        };
        if r.mode == Mode::Running && r.passed < GEMS {
            // Map the next pickup's lane and the player's position to the same scale.
            let (next, _) = course.gem(r.passed);
            let lane = |x: f32| 450 + (x * 14.).round() as i32;
            self.shape(Shape::Rect, 301, 74, 298, 15, INK);
            self.shape(Shape::Rect, 310, 80, 280, 2, 0x47617a);
            self.shape(
                Shape::Rect,
                lane(next - course.radius).max(310),
                79,
                lane(next + course.radius).min(590) - lane(next - course.radius).max(310),
                5,
                GOLD,
            );
            self.shape(Shape::Triangle, lane(r.x) - 6, 75, 12, 12, ICE);
        }
        if r.mode != Mode::Running {
            let (title, detail, hint) = match r.mode {
                Mode::Ready => (
                    "EMBER RUN",
                    format!("COLLECT {} GEMS IN {} SECONDS", course.goal, course.seconds),
                    "LEFT / RIGHT LEVEL     SPACE START",
                ),
                Mode::Paused => (
                    "PAUSED",
                    format!(
                        "{} GEMS LEFT TO COLLECT",
                        course.goal.saturating_sub(r.gems)
                    ),
                    "SPACE RESUME     R MENU",
                ),
                Mode::Finished => (
                    if r.level == 2 {
                        "SUMMIT ACE"
                    } else {
                        "RUN CLEAR"
                    },
                    format!("SCORE {}   BEST {}", r.score(), r.records[r.level]),
                    if r.level == 2 {
                        "SPACE FIRST LEVEL     R MENU"
                    } else {
                        "SPACE NEXT LEVEL     R MENU"
                    },
                ),
                Mode::Lost(reason) => (
                    "RUN OVER",
                    match reason {
                        Loss::Time => "OUT OF TIME".to_owned(),
                        Loss::Shields => "SHIELD DEPLETED".to_owned(),
                        Loss::Gems => format!("MISSED GOAL BY {} GEMS", course.goal - r.gems),
                    },
                    "SPACE RETRY     R MENU",
                ),
                Mode::Running => unreachable!(),
            };
            self.shape(Shape::Rect, 213, 94, 474, 146, INK);
            self.shape(
                Shape::Rect,
                213,
                94,
                474,
                5,
                if r.mode == Mode::Finished { GOLD } else { FIRE },
            );
            center_text(self, 113, 6, title, ICE);
            center_text(self, 169, 2, &detail, GOLD);
            center_text(self, 207, 2, hint, 0x65edee);
        } else if r.crash > 0 || r.flash > 0 {
            let hit = r.crash > 0;
            self.shape(Shape::Rect, 362, 99, 176, 36, INK);
            let message = if hit {
                "IMPACT".to_owned()
            } else {
                format!("BOOST  X{}", r.chain.min(5))
            };
            center_text(self, 110, 2, &message, if hit { FIRE } else { GOLD });
        }
        self.shape(Shape::Rect, 0, 506, 900, 34, INK);
        self.text(18, 516, 2, "LEFT RIGHT STEER   UP JUMP   DOWN BRAKE", ICE);
        if r.mode == Mode::Running {
            self.text(619, 516, 2, "SPACE PAUSE    R MENU", 0x77e8ef);
        } else {
            self.text(619, 516, 2, "GOLD GEMS GIVE BOOST", GOLD);
        }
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
                level: ((z / 6) % 3) as usize,
                mode: Mode::Running,
                passed: ((z + 16) / 32) as u32,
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
    fn race(level: usize, ms: u64) -> Run {
        let mut r = Run::default();
        for _ in 0..level {
            r.advance(&[Input::Arrow(Arrow::Right)], 0);
        }
        r.advance(&[Input::Key(32)], 0);
        for _ in 0..8000 {
            if r.mode != Mode::Running {
                break;
            }
            let mut keys = Vec::new();
            if r.passed < GEMS {
                let (x, _) = r.course().gem(r.passed);
                if x != r.target {
                    keys.push(Input::Arrow(if x > r.target {
                        Arrow::Right
                    } else {
                        Arrow::Left
                    }));
                }
            }
            let next = (r.z / 32.).floor() as i32 + 1;
            let (x, z) = r.course().obstacle(next);
            if (r.x - x).abs() < 4. && (z - r.z) < r.speed * 0.47 && r.height == 0. {
                keys.push(Input::Arrow(Arrow::Up));
            }
            r.advance(&keys, 0);
            r.advance(&[], ms);
        }
        r
    }
    #[test]
    fn keyboard_can_win_each_level() {
        for level in 0..3 {
            let mut r = race(level, 150);
            assert_eq!(
                r.mode,
                Mode::Finished,
                "level {level} gems {} hits {} time {}",
                r.gems,
                r.hits,
                r.ticks
            );
            assert!(r.gems >= r.course().goal);
            let record = r.score();
            vetorim_vector::GeometryCache::default()
                .assemble(&frame(&r).figures)
                .unwrap();
            assert_eq!(r.records[level], record);
            r.advance(&[Input::Key(32)], 150);
            assert_eq!(
                (r.mode, r.level, r.gems, r.ticks),
                (Mode::Ready, (level + 1) % 3, 0, 0)
            );
            assert_eq!(r.records[level], record);
        }
    }
    #[test]
    fn finish_is_stable_across_frame_rates() {
        let finish = |ms| {
            let mut r = Run {
                mode: Mode::Running,
                z: FINISH - 8.,
                speed: 25.,
                gems: 6,
                passed: GEMS,
                ..Run::default()
            };
            while r.mode == Mode::Running {
                r.advance(&[], ms);
            }
            assert_eq!(r.mode, Mode::Finished);
            assert_eq!(r.z, FINISH);
            let time = r.ticks;
            r.advance(&[], 200);
            assert_eq!(r.ticks, time);
            time
        };
        assert_eq!(finish(16), finish(47));
    }
    #[test]
    fn idle_sled_cannot_win_and_selection_wraps() {
        let mut r = Run::default();
        r.advance(&[Input::Arrow(Arrow::Left)], 0);
        assert_eq!(r.level, 2);
        for _ in 0..3 {
            r.advance(&[Input::Arrow(Arrow::Right), Input::Key(32)], 0);
            for _ in 0..241 {
                r.advance(&[], 250);
            }
            assert!(
                matches!(r.mode, Mode::Lost(_)),
                "idle win at level {}",
                r.level
            );
            assert_eq!(r.records, [0; 3]);
            vetorim_vector::GeometryCache::default()
                .assemble(&frame(&r).figures)
                .unwrap();
            r.advance(&[Input::Key(82)], 0);
        }
    }

    #[test]
    fn chain_bonus_caps_and_breaks_on_a_miss() {
        let mut r = Run::default();
        for i in 0..6 {
            (r.x, r.z) = r.course().gem(i);
            r.collect();
        }
        assert_eq!((r.points, r.gems, r.speed), (2000, 6, 18.));
        r.x = 10.;
        r.z = r.course().gem(6).1;
        r.collect();
        assert_eq!((r.points, r.gems, r.chain), (2000, 6, 0));
        (r.x, r.z) = r.course().gem(7);
        r.collect();
        assert_eq!((r.points, r.gems, r.chain), (2100, 7, 1));
    }

    #[test]
    fn winning_bonuses_and_personal_bests_are_independent() {
        let mut r = Run::default();
        let win = |r: &mut Run, ticks: u32, hits: u32| {
            r.advance(&[Input::Key(32)], 0);
            r.z = FINISH - 0.01;
            r.passed = GEMS;
            r.gems = 12;
            r.points = 2400;
            r.hits = hits;
            r.ticks = ticks - 1;
            r.advance(&[], 10);
            assert_eq!(r.mode, Mode::Finished);
        };
        // Easy, 2400 points + 1750 hundredths + four shields.
        win(&mut r, 4250, 2);
        assert_eq!(r.score(), 5150);
        assert_eq!(r.records, [5150, 0, 0]);
        r.advance(&[Input::Key(82)], 0);
        win(&mut r, 5000, 4);
        assert_eq!(r.score(), 3900);
        assert_eq!(r.records, [5150, 0, 0]);
        r.advance(&[Input::Key(32)], 0);
        win(&mut r, 4000, 1);
        assert_eq!(r.score(), 3650);
        assert_eq!(r.records, [5150, 3650, 0]);
        r.advance(&[Input::Key(82), Input::Arrow(Arrow::Left)], 0);
        win(&mut r, 4100, 1);
        assert_eq!(r.records, [5550, 3650, 0]);
    }
    #[test]
    fn losses_and_retry() {
        for (reason, z, hits, ticks) in [
            (Loss::Gems, FINISH - 0.01, 0, 0),
            (Loss::Time, 100., 0, 3499),
            (Loss::Shields, 32., 1, 0),
        ] {
            let x = LEVELS[2].obstacle(1).0;
            let mut r = Run {
                mode: Mode::Running,
                level: 2,
                x,
                target: x,
                speed: 15.,
                z,
                hits,
                ticks,
                passed: GEMS,
                ..Run::default()
            };
            r.advance(&[], 20);
            assert_eq!(r.mode, Mode::Lost(reason));
            let frozen = r.ticks;
            r.advance(&[], 250);
            assert_eq!(r.ticks, frozen);
            r.advance(&[Input::Key(32)], 100);
            assert_eq!(
                (r.mode, r.level, r.ticks, r.hits, r.passed),
                (Mode::Running, 2, 0, 0, 0)
            );
        }
    }
    #[test]
    fn last_tick_and_single_collection() {
        let (x, z) = LEVELS[0].gem(0);
        let mut r = Run {
            mode: Mode::Running,
            x,
            target: x,
            z: z - 0.01,
            ..Run::default()
        };
        r.advance(&[], 100);
        assert_eq!((r.gems, r.points, r.chain), (1, 100, 1));
        r.advance(&[Input::Key(32)], 0);
        r.advance(&[], 250);
        assert_eq!((r.ticks, r.gems), (10, 1));
        let mut final_run = Run {
            mode: Mode::Running,
            z: FINISH - 0.01,
            speed: 25.,
            gems: 6,
            passed: GEMS,
            ticks: 5999,
            ..Run::default()
        };
        final_run.advance(&[Input::Key(32)], 10);
        assert_eq!(final_run.mode, Mode::Finished);
    }
}
