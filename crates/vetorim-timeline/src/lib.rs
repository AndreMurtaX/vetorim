use vetorim_core::{Easing, Point};
#[derive(Default)]
pub struct Track {
    pub running: bool,
    pub reversed: bool,
    pub elapsed: u64,
}
impl Track {
    pub fn advance(&mut self, ms: u64, period: u32) {
        if self.running && period != 0 {
            let duration = u64::from(period);
            let step = ms % duration;
            let delta = if self.reversed { duration - step } else { step };
            self.elapsed = (self.elapsed % duration + delta) % duration;
        }
    }
    /// Round the triangular phase to one of 65 validated shape poses.
    pub fn shape_step(&self, period: u32) -> usize {
        if period == 0 {
            return 0;
        }
        let duration = u64::from(period);
        let t = self.elapsed % duration;
        ((t.min(duration - t) * 128 + duration / 2) / duration) as usize
    }
    /// Sample validated [cycle thousandth, percent] pairs, returning to full strength.
    /// Keep both host calculations integral until the final normalized division.
    pub fn opacity_factor(&self, period: u32, keys: &[[u16; 2]]) -> f64 {
        self.property(period, keys, 100., 100.)
    }
    /// Interpolate signed offsets without folding full turns into the shortest arc.
    pub fn rotation_offset(&self, period: u32, keys: &[[i16; 2]]) -> f64 {
        self.property(period, keys, 0., 1.)
    }
    fn property<T: Copy + Into<f64>>(
        &self,
        period: u32,
        keys: &[[T; 2]],
        rest: f64,
        unit: f64,
    ) -> f64 {
        if period == 0 || keys.is_empty() {
            return rest / unit;
        }
        let duration = f64::from(period);
        let time = (self.elapsed % u64::from(period)) as f64 * 1000.;
        let (mut left, mut a) = (0., rest);
        for [position, b] in keys
            .iter()
            .map(|&key| key.map(Into::into))
            .chain([[1000., rest]])
        {
            let right = position * duration;
            if time < right {
                return ((right - time) * a + (time - left) * b) / ((right - left) * unit);
            }
            (left, a) = (right, b);
        }
        rest / unit
    }
    /// Sample offsets from the rest position. Each leg takes an equal share of the loop.
    pub fn path_offset(&self, delta: Point, waypoints: &[Point], period: u32) -> Point {
        self.sample(delta, waypoints, period, &[], Easing::Smooth)
    }
    /// Each weight is a share of the full loop. The final share returns to rest.
    pub fn timed_offset(
        &self,
        delta: Point,
        waypoints: &[Point],
        period: u32,
        weights: &[u8],
    ) -> Point {
        self.sample(delta, waypoints, period, weights, Easing::Smooth)
    }
    pub fn sample(
        &self,
        delta: Point,
        waypoints: &[Point],
        period: u32,
        weights: &[u8],
        easing: Easing,
    ) -> Point {
        if period == 0 {
            return Point::default();
        }
        if weights.len() != waypoints.len() + 2
            || weights.contains(&0)
            || weights.iter().all(|v| *v == weights[0])
        {
            if easing.is_smooth() && waypoints.is_empty() {
                // Preserve the original full-cycle cosine and its rounding at half pixels.
                return self.offset(delta, period);
            }
            let duration = u64::from(period);
            let scaled = (self.elapsed % duration) * (waypoints.len() as u64 + 2);
            return Self::sample_leg(
                delta,
                waypoints,
                (scaled / duration) as usize,
                (scaled % duration) as f64 / duration as f64,
                easing,
            );
        }
        let total: u64 = weights.iter().map(|&w| u64::from(w)).sum();
        let duration = u64::from(period);
        let mut remaining = (self.elapsed % duration) * total;
        for (leg, &weight) in weights.iter().enumerate() {
            let span = u64::from(weight) * duration;
            if remaining < span {
                return Self::sample_leg(
                    delta,
                    waypoints,
                    leg,
                    remaining as f64 / span as f64,
                    easing,
                );
            }
            remaining -= span;
        }
        Point::default()
    }
    fn sample_leg(
        delta: Point,
        waypoints: &[Point],
        leg: usize,
        phase: f64,
        easing: Easing,
    ) -> Point {
        let point = |i: usize| match i {
            0 => Point::default(),
            1 => delta,
            _ => waypoints.get(i - 2).copied().unwrap_or_default(),
        };
        let (a, b) = (point(leg), point(leg + 1));
        let k = match easing {
            Easing::Smooth => 0.5 - 0.5 * (phase * std::f64::consts::PI).cos(),
            Easing::Linear => phase,
        };
        let interpolate = |start: i32, end: i32| {
            (f64::from(start) + (f64::from(end) - f64::from(start)) * k).round() as i32
        };
        Point {
            x: interpolate(a.x, b.x),
            y: interpolate(a.y, b.y),
        }
    }
    pub fn offset(&self, delta: Point, period: u32) -> Point {
        let phase = self.elapsed as f64 / period as f64;
        let k = 0.5 - 0.5 * (phase * std::f64::consts::TAU).cos();
        Point {
            x: (delta.x as f64 * k).round() as i32,
            y: (delta.y as f64 * k).round() as i32,
        }
    }
}
#[test]
fn loop_and_pause() {
    let mut t = Track {
        running: true,
        reversed: false,
        elapsed: 0,
    };
    let p = Point { x: 5, y: -30 };
    t.advance(500, 1000);
    assert_eq!(t.offset(p, 1000), p);
    t.running = false;
    t.advance(10, 1000);
    assert_eq!(t.elapsed, 500);
    t.running = true;
    t.advance(500, 1000);
    assert_eq!(t.elapsed, 0);
}

#[test]
fn eased_segments_and_hold() {
    let mut t = Track {
        running: true,
        reversed: false,
        elapsed: 0,
    };
    let d = Point { x: -100, y: 0 };
    let points = [d, Point { x: 100, y: 0 }];
    for (ms, x) in [
        (250, -15),
        (750, -100),
        (1000, -100),
        (500, 0),
        (500, 100),
        (500, 50),
        (500, 0),
    ] {
        t.advance(ms, 4000);
        assert_eq!(t.path_offset(d, &points, 4000).x, x);
    }
    t.advance(100, 101);
    assert_eq!(t.path_offset(d, &points, 101).x, 0);
    t.advance(1, 101);
    assert_eq!(t.path_offset(d, &points, 101), Point::default());
}

#[test]
fn weighted_loop() {
    let d = Point { x: 400, y: 0 };
    let points = [Point { x: 400, y: 200 }];
    let mut t = Track {
        running: true,
        reversed: false,
        elapsed: 0,
    };
    for (elapsed, x, y) in [
        (0, 0, 0),
        (500, 200, 0),
        (1000, 400, 0),
        (2000, 400, 100),
        (3000, 400, 200),
        (3500, 200, 100),
        (4000, 0, 0),
    ] {
        t.elapsed = elapsed;
        let p = t.timed_offset(d, &points, 4000, &[1, 2, 1]);
        assert_eq!(p, Point { x, y });
        t.elapsed *= 2;
        assert_eq!(t.timed_offset(d, &points, 8000, &[1, 2, 1]), p);
    }
    t.elapsed = 0;
    t.advance(750, 1000);
    t.running = false;
    t.advance(10, 1000);
    assert_eq!(t.timed_offset(d, &[], 1000, &[3, 1]), d);
    t.running = true;
    t.advance(250, 1000);
    assert_eq!(t.timed_offset(d, &[], 1000, &[3, 1]), Point::default());
}
#[test]
fn default_timing_is_exact() {
    let d = Point { x: -99, y: 37 };
    let more = [Point { x: 8, y: -124 }];
    for points in [&more[..], &[][..]] {
        for elapsed in 0..337 {
            let t = Track {
                elapsed,
                running: true,
                reversed: false,
            };
            // Keep the expected values independent of the new sampling API.
            let old = if points.is_empty() {
                t.offset(d, 337)
            } else {
                let stops = [Point::default(), d, more[0], Point::default()];
                let index = (elapsed * 3 / 337) as usize;
                let phase = (elapsed * 3 % 337) as f64 / 337.;
                let factor = 0.5 - 0.5 * (phase * std::f64::consts::PI).cos();
                let (a, b) = (stops[index], stops[index + 1]);
                Point {
                    x: (a.x as f64 + (b.x - a.x) as f64 * factor).round() as i32,
                    y: (a.y as f64 + (b.y - a.y) as f64 * factor).round() as i32,
                }
            };
            assert_eq!(old, t.path_offset(d, points, 337));
            assert_eq!(old, t.timed_offset(d, points, 337, &[]));
            assert_eq!(
                old,
                t.timed_offset(d, points, 337, &vec![7; points.len() + 2])
            );
        }
    }
}

#[test]
fn linear_legs_and_return() {
    let d = Point { x: 200, y: -80 };
    let sample = |elapsed, points: &[Point], weights: &[u8], easing| {
        Track {
            elapsed,
            running: false,
            reversed: false,
        }
        .sample(d, points, 4000, weights, easing)
    };
    assert_eq!(
        sample(500, &[], &[], Easing::Linear),
        Point { x: 50, y: -20 }
    );
    assert_eq!(
        sample(500, &[], &[], Easing::Smooth),
        Point { x: 29, y: -12 }
    );
    assert_eq!(
        sample(3500, &[], &[2, 2], Easing::Linear),
        Point { x: 50, y: -20 }
    );
    let weighted = |elapsed| {
        sample(
            elapsed,
            &[Point { x: 200, y: 120 }],
            &[1, 2, 1],
            Easing::Linear,
        )
    };
    assert_eq!(weighted(1000), d);
    assert_eq!(weighted(1500), Point { x: 200, y: -30 });
    assert_eq!(weighted(3000), Point { x: 200, y: 120 });
    assert_eq!(weighted(3750), Point { x: 50, y: 30 });
    assert_eq!(weighted(4000), Point::default());
}

#[test]
fn reverse_weighted_clock() {
    let mut t = Track {
        running: true,
        reversed: true,
        elapsed: 0,
    };
    let d = Point { x: 200, y: 0 };
    let stops = [Point { x: 200, y: 400 }];
    t.advance(500, 4000);
    assert_eq!(t.elapsed, 3500);
    assert_eq!(
        t.sample(d, &stops, 4000, &[1, 2, 1], Easing::Linear),
        Point { x: 100, y: 200 }
    );
    t.advance(1500, 4000);
    assert_eq!(
        t.sample(d, &stops, 4000, &[1, 2, 1], Easing::Linear),
        Point { x: 200, y: 200 }
    );
    t.advance(u64::MAX, 4000);
    assert_eq!(t.elapsed, 2385);
    t.reversed = false;
    t.advance(u64::MAX, 4000);
    assert_eq!(t.elapsed, 2000);
}

#[test]
fn opacity_keys_clock() {
    let keys = [[250, 0], [750, 80]];
    let mut track = Track {
        running: true,
        ..Track::default()
    };
    let factor = |t: &Track| t.opacity_factor(2000, &keys);
    assert_eq!(factor(&track), 1.);
    track.advance(250, 2000);
    assert_eq!(factor(&track), 0.5);
    track.advance(250, 2000);
    assert_eq!(factor(&track), 0.);
    track.running = false;
    track.advance(400, 2000);
    assert_eq!(factor(&track), 0.);
    track.running = true;
    track.advance(500, 2000);
    assert_eq!(factor(&track), 0.4);
    track.advance(500, 2000);
    assert_eq!(factor(&track), 0.8);
    track.advance(250, 2000);
    assert_eq!(factor(&track), 0.9);
    track.advance(250, 2000);
    assert_eq!(factor(&track), 1.);
    track.reversed = true;
    track.advance(500, 2000);
    assert_eq!(factor(&track), 0.8);
    track.elapsed = 1;
    assert_eq!(
        track.opacity_factor(101, &[[1, 0], [11, 100]]),
        899. / 1010.
    );
    assert_eq!(track.opacity_factor(0, &keys), 1.);
}

#[test]
fn rotation_keys_clock() {
    let keys = [[500, 720], [750, -90]];
    let sample = |elapsed| {
        Track {
            elapsed,
            ..Track::default()
        }
        .rotation_offset(4000, &keys)
    };
    for (ms, degrees) in [
        (0, 0.),
        (250, 90.),
        (1000, 360.),
        (2000, 720.),
        (2500, 315.),
        (3000, -90.),
        (3500, -45.),
        (4000, 0.),
    ] {
        assert_eq!(sample(ms), degrees);
    }
    let t = Track {
        elapsed: 1,
        ..Track::default()
    };
    assert_eq!(
        t.rotation_offset(101, &[[1, -3600], [11, 3600]]),
        3600. * (899. - 111.) / 1010.
    );
    assert_eq!(t.rotation_offset(0, &keys), 0.);
}

#[test]
fn shape_tween_clock() {
    let step = |elapsed, period| {
        Track {
            elapsed,
            ..Track::default()
        }
        .shape_step(period)
    };
    for (time, expected) in [
        (0, 0),
        (7, 0),
        (8, 1),
        (500, 32),
        (1000, 64),
        (1500, 32),
        (1992, 1),
        (2000, 0),
    ] {
        assert_eq!(step(time, 2000), expected);
    }
    for t in 0..=101 {
        assert_eq!(step(t, 101), step(101 - t, 101));
    }
    assert_eq!(step(1, 256), 1);
    assert_eq!(step(u64::MAX, 0), 0);
}
