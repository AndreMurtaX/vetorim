use crate::Point;
use serde::{
    Deserialize, Serialize,
    de::{Error, SeqAccess, Visitor},
};
use std::{fmt, sync::Arc};

/// Coordinates are absolute within a 10000 by 10000 local design box.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathPart {
    Anchor,
    Incoming,
    Outgoing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Knot {
    pub anchor: Point,
    pub incoming: Point,
    pub outgoing: Point,
}

impl Knot {
    pub fn corner(anchor: Point) -> Self {
        Self {
            anchor,
            incoming: anchor,
            outgoing: anchor,
        }
    }
    fn row(self) -> [i32; 6] {
        [
            self.anchor.x,
            self.anchor.y,
            self.incoming.x,
            self.incoming.y,
            self.outgoing.x,
            self.outgoing.y,
        ]
    }
}

#[derive(Debug)]
struct Geometry {
    knots: Vec<Knot>,
    contour: Vec<(f64, f64)>,
}

/// Immutable geometry shared by undo snapshots and runtime frames.
#[derive(Clone, Debug)]
pub struct ClosedPath(Arc<Geometry>);
impl PartialEq for ClosedPath {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.knots() == other.knots()
    }
}
impl Eq for ClosedPath {}

const GRID: i32 = 10000;
const STEPS: i64 = 32;
type Sample = [i64; 2];

// Keep the common cubic denominator until all topology checks are complete.
fn sample(a: Knot, b: Knot, t: i64) -> Sample {
    let u = STEPS - t;
    let eval = |p, q, r, s| {
        u * u * u * i64::from(p)
            + 3 * u * u * t * i64::from(q)
            + 3 * u * t * t * i64::from(r)
            + t * t * t * i64::from(s)
    };
    [
        eval(a.anchor.x, a.outgoing.x, b.incoming.x, b.anchor.x),
        eval(a.anchor.y, a.outgoing.y, b.incoming.y, b.anchor.y),
    ]
}
fn side(a: Sample, b: Sample, c: Sample) -> i64 {
    ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).signum()
}
fn simple(points: &[Sample]) -> bool {
    let n = points.len();
    let mut edges = Vec::with_capacity(n);
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        let c = points[(i + 2) % n];
        if a == b
            || (side(a, b, c) == 0
                && (a[0] - b[0]) * (c[0] - b[0]) + (a[1] - b[1]) * (c[1] - b[1]) > 0)
        {
            return false;
        }
        edges.push((a[0].min(b[0]), a[0].max(b[0]), i));
    }
    edges.sort_unstable();
    for (k, &(_, end, i)) in edges.iter().enumerate() {
        let a = points[i];
        let b = points[(i + 1) % n];
        for &(start, _, j) in &edges[k + 1..] {
            if start > end {
                break;
            }
            if (i + 1) % n == j || (j + 1) % n == i {
                continue;
            }
            let c = points[j];
            let d = points[(j + 1) % n];
            if a[1].max(b[1]) < c[1].min(d[1]) || c[1].max(d[1]) < a[1].min(b[1]) {
                continue;
            }
            if side(a, b, c) * side(a, b, d) <= 0 && side(c, d, a) * side(c, d, b) <= 0 {
                return false;
            }
        }
    }
    true
}
impl ClosedPath {
    pub const LIMIT: usize = 32;
    pub fn new(knots: Vec<Knot>) -> Result<Self, &'static str> {
        if !(3..=Self::LIMIT).contains(&knots.len()) {
            return Err("Expected 3 through 32 path knots");
        }
        for (i, k) in knots.iter().enumerate() {
            if k.row().iter().any(|v| !(0..=GRID).contains(v)) {
                return Err("Path coordinate outside 0 through 10000");
            }
            if knots[..i].iter().any(|p| p.anchor == k.anchor) {
                return Err("Duplicate path anchor");
            }
        }
        let mut points = Vec::with_capacity(knots.len());
        for (i, &a) in knots.iter().enumerate() {
            let b = knots[(i + 1) % knots.len()];
            let count = if a.outgoing == a.anchor && b.incoming == b.anchor {
                1
            } else {
                STEPS
            };
            for t in 0..count {
                points.push(sample(a, b, t));
            }
        }
        if !simple(&points) {
            return Err("Path contour crosses, touches or doubles back");
        }
        let scale = f64::from(GRID) * STEPS.pow(3) as f64;
        let contour = points
            .into_iter()
            .map(|[x, y]| (x as f64 / scale, y as f64 / scale))
            .collect();
        Ok(Self(Arc::new(Geometry { knots, contour })))
    }
    /// Blend absolute knot coordinates in the local grid. Validate the rounded result.
    pub fn tween_pose(&self, target: &Self, step: u16) -> Result<Self, &'static str> {
        if self.knots().len() != target.knots().len() {
            return Err("Shape tween requires equal knot counts");
        }
        if step > 64 {
            return Err("Expected shape step 0 through 64");
        }
        if step == 0 {
            return Ok(self.clone());
        }
        if step == 64 {
            return Ok(target.clone());
        }
        let t = i32::from(step);
        let blend = |a: i32, b: i32| (a * (64 - t) + b * t + 32) / 64;
        let pair = |a: Point, b: Point| Point {
            x: blend(a.x, b.x),
            y: blend(a.y, b.y),
        };
        Self::new(
            self.knots()
                .iter()
                .zip(target.knots())
                .map(|(a, b)| Knot {
                    anchor: pair(a.anchor, b.anchor),
                    incoming: pair(a.incoming, b.incoming),
                    outgoing: pair(a.outgoing, b.outgoing),
                })
                .collect(),
        )
    }
    pub fn knots(&self) -> &[Knot] {
        &self.0.knots
    }
    /// Normalized polygon, implicitly closed. Each curved edge contributes 32 chords.
    pub fn contour(&self) -> &[(f64, f64)] {
        &self.0.contour
    }
    /// Map an anchor or handle into local pixels without modifying source geometry.
    pub fn local_point(&self, index: usize, part: PathPart, size: Point) -> Option<[f64; 2]> {
        if size.x <= 0 || size.y <= 0 {
            return None;
        }
        let k = self.knots().get(index)?;
        let p = match part {
            PathPart::Anchor => k.anchor,
            PathPart::Incoming => k.incoming,
            PathPart::Outgoing => k.outgoing,
        };
        Some([
            f64::from(p.x) * f64::from(size.x) / f64::from(GRID),
            f64::from(p.y) * f64::from(size.y) / f64::from(GRID),
        ])
    }
    pub fn edited(&self, index: usize, part: PathPart, point: Point) -> Result<Self, &'static str> {
        if !(0..=GRID).contains(&point.x) || !(0..=GRID).contains(&point.y) {
            return Err("Invalid path edit coordinate");
        }
        let mut knots = self.knots().to_vec();
        let knot = knots.get_mut(index).ok_or("Unknown path anchor")?;
        match part {
            PathPart::Anchor => {
                let delta = Point {
                    x: point.x - knot.anchor.x,
                    y: point.y - knot.anchor.y,
                };
                knot.anchor = point;
                knot.incoming = knot.incoming.offset(delta);
                knot.outgoing = knot.outgoing.offset(delta);
            }
            PathPart::Incoming => knot.incoming = point,
            PathPart::Outgoing => knot.outgoing = point,
        }
        Self::new(knots)
    }
}

impl Serialize for ClosedPath {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(self.knots().iter().map(|k| k.row()))
    }
}
impl<'de> Deserialize<'de> for ClosedPath {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Knots;
        impl<'de> Visitor<'de> for Knots {
            type Value = ClosedPath;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a list of six-coordinate path knots")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut rows: A) -> Result<ClosedPath, A::Error> {
                let mut knots = Vec::new();
                while let Some([x, y, ix, iy, ox, oy]) = rows.next_element::<[i32; 6]>()? {
                    if knots.len() == ClosedPath::LIMIT {
                        return Err(A::Error::custom("Too many path knots"));
                    }
                    knots.push(Knot {
                        anchor: Point { x, y },
                        incoming: Point { x: ix, y: iy },
                        outgoing: Point { x: ox, y: oy },
                    });
                }
                ClosedPath::new(knots).map_err(A::Error::custom)
            }
        }
        d.deserialize_seq(Knots)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(x: i32, y: i32) -> Point {
        Point { x, y }
    }
    fn square() -> ClosedPath {
        ClosedPath::new(
            [p(1000, 1000), p(9000, 1000), p(9000, 9000), p(1000, 9000)]
                .map(Knot::corner)
                .to_vec(),
        )
        .unwrap()
    }
    #[test]
    fn closing_curve_and_edit_isolation() {
        let straight = square();
        assert_eq!(
            straight.contour(),
            &[(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)]
        );
        let curved = straight
            .edited(3, PathPart::Outgoing, p(5000, 9000))
            .unwrap()
            .edited(0, PathPart::Incoming, p(5000, 1000))
            .unwrap();
        assert_eq!(curved.contour().len(), 35);
        assert_eq!(curved.contour()[19], (0.4, 0.5));
        let moved = curved.edited(0, PathPart::Anchor, p(1200, 1100)).unwrap();
        assert_eq!(moved.knots()[0].incoming, p(5200, 1100));
        assert_eq!(moved.knots()[0].outgoing, p(1200, 1100));
        assert_eq!(moved.knots()[3], curved.knots()[3]);
        assert!(curved.edited(0, PathPart::Anchor, p(8000, 1000)).is_err());
        assert!(
            curved
                .edited(0, PathPart::Incoming, p(i32::MIN, i32::MAX))
                .is_err()
        );
        assert!(curved.edited(4, PathPart::Anchor, p(0, 0)).is_err());
        assert_eq!(curved.knots()[0].incoming, p(5000, 1000));
        assert_eq!(straight, square());
    }
    #[test]
    fn resize_keeps_control_data() {
        let path = square().edited(0, PathPart::Outgoing, p(4500, 0)).unwrap();
        let before = path.knots().to_vec();
        for (size, expected) in [
            (p(100, 200), [45., 0.]),
            (p(200, 100), [90., 0.]),
            (p(10, 50), [4.5, 0.]),
        ] {
            assert_eq!(
                path.local_point(0, PathPart::Outgoing, size),
                Some(expected)
            );
        }
        assert_eq!(
            path.local_point(0, PathPart::Anchor, p(200, 100)),
            Some([20., 10.])
        );
        assert_eq!(path.local_point(0, PathPart::Incoming, p(0, 10)), None);
        assert_eq!(path.knots(), before);
    }

    #[test]
    fn full_curve_budget() {
        let knots = (0..32)
            .map(|i| {
                let t = f64::from(i) * std::f64::consts::TAU / 32.;
                let x = 5000. + 4000. * t.cos();
                let y = 5000. + 4000. * t.sin();
                let control = |r: f64| {
                    p(
                        (x - r * t.sin()).round() as i32,
                        (y + r * t.cos()).round() as i32,
                    )
                };
                Knot {
                    anchor: control(0.),
                    incoming: control(-260.),
                    outgoing: control(260.),
                }
            })
            .collect();
        let path = ClosedPath::new(knots).unwrap();
        assert_eq!(path.contour().len(), 1024);
    }

    #[test]
    fn path_topology_and_limits() {
        for points in [
            vec![p(0, 0), p(0, 1)],
            vec![p(0, 0), p(0, 1), p(0, 2)],
            vec![p(0, 0), p(10, 10), p(0, 10), p(9, 0)],
            vec![p(0, 0), p(10, 0), p(5, 0), p(5, 5)],
            vec![p(0, 0), p(10, 0), p(10, 10), p(5, 0), p(0, 10)],
            vec![p(0, 0), p(1, 0), p(0, 1), p(0, 0)],
            vec![p(0, 0), p(1, 0), p(0, 10001)],
        ] {
            assert!(ClosedPath::new(points.into_iter().map(Knot::corner).collect()).is_err());
        }
        let mut knots: Vec<_> = (0..30).map(|x| Knot::corner(p(x, 0))).collect();
        knots.extend([Knot::corner(p(29, 10000)), Knot::corner(p(0, 10000))]);
        assert_eq!(ClosedPath::new(knots.clone()).unwrap().contour().len(), 32);
        knots.push(Knot::corner(p(0, 1)));
        assert!(ClosedPath::new(knots).is_err());
    }
}
