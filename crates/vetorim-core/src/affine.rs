use crate::Point;

/// Canvas order [a, b, c, d, tx, ty]. Only checked constructors create transforms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine([f64; 6]);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

impl Bounds {
    /// Area intersection excludes objects that only touch at an edge.
    pub fn overlaps(self, other: Self) -> bool {
        (0..2).all(|i| self.min[i].max(other.min[i]) < self.max[i].min(other.max[i]))
    }
}

// All coefficients are finite by construction.
impl Eq for Affine {}

impl Affine {
    pub fn origin(self) -> Point {
        let [_, _, _, _, x, y] = self.0;
        let round = |v: f64| {
            if v.fract() == -0.5 {
                v.ceil() as i32
            } else {
                v.round() as i32
            }
        };
        Point {
            x: round(x),
            y: round(y),
        }
    }
    pub fn is_translation(self) -> bool {
        self.0[..4] == [1., 0., 0., 1.] && self.0[4].fract() == 0. && self.0[5].fract() == 0.
    }

    pub const IDENTITY: Self = Self([1., 0., 0., 1., 0., 0.]);

    fn checked(values: [f64; 6]) -> Option<Self> {
        (values[..4].iter().all(|n| n.abs() <= 1024.)
            && values[4..].iter().all(|n| n.abs() <= 16_777_216.))
        .then_some(Self(values))
    }

    /// Scale about the local origin, turn clockwise in screen space, then translate.
    pub fn local(pos: Point, degrees: f64, sx: f64, sy: f64) -> Option<Self> {
        if !degrees.is_finite() || sx.abs() > 1024. || sy.abs() > 1024. {
            return None;
        }
        let angle = degrees % 360.;
        let (sin, cos) = match angle {
            0. => (0., 1.),
            90. | -270. => (1., 0.),
            180. | -180. => (0., -1.),
            270. | -90. => (-1., 0.),
            _ => angle.to_radians().sin_cos(),
        };
        Self::checked([
            cos * sx,
            sin * sx,
            -sin * sy,
            cos * sy,
            f64::from(pos.x),
            f64::from(pos.y),
        ])
    }

    pub fn coefficients(self) -> [f64; 6] {
        self.0
    }

    pub fn map(self, [x, y]: [f64; 2]) -> [f64; 2] {
        let [a, b, c, d, tx, ty] = self.0;
        [a * x + c * y + tx, b * x + d * y + ty]
    }

    /// Compose without decomposing shear introduced by a rotated child.
    pub fn child(self, local: Self) -> Option<Self> {
        // A collapsed subtree must not regain area through rounding errors.
        self.determinant()?;
        let [a, b, c, d, _, _] = self.0;
        let [u, v, w, z, x, y] = local.0;
        let [tx, ty] = self.map([x, y]);
        Self::checked([
            a * u + c * v,
            b * u + d * v,
            a * w + c * z,
            b * w + d * z,
            tx,
            ty,
        ])
    }

    fn determinant(self) -> Option<f64> {
        let [a, b, c, d, _, _] = self.0;
        let det = a * d - b * c;
        let scale = a.abs().max(b.abs()).max(c.abs()).max(d.abs()).max(1.);
        (det.abs() > 1e-12 * scale * scale).then_some(det)
    }

    pub fn unmap(self, [x, y]: [f64; 2]) -> Option<[f64; 2]> {
        let det = self.determinant()?;
        let [a, b, c, d, tx, ty] = self.0;
        let (x, y) = (x - tx, y - ty);
        let p = [(d * x - c * y) / det, (a * y - b * x) / det];
        p.iter().all(|n| n.is_finite()).then_some(p)
    }

    pub fn bounds(self, size: Point) -> Option<Bounds> {
        self.determinant()?;
        if size.x <= 0 || size.y <= 0 {
            return None;
        }
        let (w, h) = (f64::from(size.x), f64::from(size.y));
        let mut min = self.map([0., 0.]);
        let mut max = min;
        for corner in [[w, 0.], [0., h], [w, h]] {
            let point = self.map(corner);
            for i in 0..2 {
                min[i] = min[i].min(point[i]);
                max[i] = max[i].max(point[i]);
            }
        }
        Some(Bounds { min, max })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarter_turn_reflection_and_offstage_bounds() {
        let m = Affine::local(Point { x: -40, y: 10 }, 450., -2., 3.).unwrap();
        assert_eq!(m.map([4., 5.]), [-55., 2.]);
        assert_eq!(m.unmap([-55., 2.]), Some([4., 5.]));
        assert_eq!(
            m,
            Affine::local(Point { x: -40, y: 10 }, -270., -2., 3.).unwrap()
        );
        let size = Point { x: 4, y: 5 };
        let b = m.bounds(size).unwrap();
        assert_eq!(
            b,
            Bounds {
                min: [-55., 2.],
                max: [-40., 10.]
            }
        );
        let other = |x| {
            Affine::local(Point { x, y: 2 }, 0., 1., 1.)
                .unwrap()
                .bounds(size)
                .unwrap()
        };
        assert!(!b.overlaps(other(-40)));
        assert!(b.overlaps(other(-41)));
    }

    #[test]
    fn nested_nonuniform_rotation_preserves_shear() {
        let parent = Affine::local(Point { x: 20, y: 40 }, -90., 3., 0.5).unwrap();
        let child = Affine::local(Point { x: 5, y: 7 }, 37., -1., 2.).unwrap();
        let m = parent.child(child).unwrap();
        assert_eq!(m.map([0., 0.]), [23.5, 25.]);
        for p in [[0., 0.], [25., -8.], [1.5, 0.125]] {
            let world = m.map(p);
            let expected = parent.map(child.map(p));
            let local = m.unmap(world).unwrap();
            for i in 0..2 {
                assert!((expected[i] - world[i]).abs() < 1e-12);
                assert!((p[i] - local[i]).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn invalid_inputs_and_singular_transforms() {
        let p = Point::default();
        for n in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(Affine::local(p, n, 1., 1.).is_none());
            assert!(Affine::local(p, 0., n, 1.).is_none());
            assert!(Affine::IDENTITY.unmap([n, 0.]).is_none());
        }
        for sx in [0., 1e-14] {
            let m = Affine::local(p, 45., sx, 1.).unwrap();
            assert!(m.unmap([1., 2.]).is_none());
            assert!(m.bounds(Point { x: 4, y: 7 }).is_none());
        }
        assert!(Affine::IDENTITY.bounds(p).is_none());
        assert!(Affine::local(p, 45., 1025., 1.).is_none());
        let edge = Affine::local(
            Point {
                x: 16_777_216,
                y: 0,
            },
            0.,
            1.,
            1.,
        )
        .unwrap();
        assert!(
            edge.child(Affine::local(Point { x: 1, y: 0 }, 0., 1., 1.).unwrap())
                .is_none()
        );
    }
}
