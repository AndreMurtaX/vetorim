use vetorim_core::{Affine, Point, Shape};
#[derive(Clone)]
pub struct Sprite {
    pub pos: Point,
    pub size: Point,
    pub shape: Shape,
}
impl Sprite {
    pub fn contains(&self, p: Point) -> bool {
        let dx = i64::from(p.x) - i64::from(self.pos.x);
        let dy = i64::from(p.y) - i64::from(self.pos.y);
        let (w, h) = (i64::from(self.size.x), i64::from(self.size.y));
        if w <= 0 || h <= 0 || !(0..=w).contains(&dx) || !(0..=h).contains(&dy) {
            return false;
        }
        if self.shape == Shape::Triangle {
            let apex = w / 2;
            return dx * h >= apex * (h - dy) && (w - dx) * h >= (w - apex) * (h - dy);
        }
        self.contains_local([dx as f64, dy as f64])
    }
    /// Test the original contour after inverse mapping a stage point.
    pub fn contains_local(&self, [dx, dy]: [f64; 2]) -> bool {
        let (w, h) = (f64::from(self.size.x), f64::from(self.size.y));
        if w <= 0. || h <= 0. || !(0.0..=w).contains(&dx) || !(0.0..=h).contains(&dy) {
            return false;
        }
        let x = dx / w;
        let y = dy / h;
        match self.shape {
            Shape::Diamond | Shape::Star | Shape::Path(_) => {
                let points = self.shape.contour();
                let mut inside = false;
                let (mut ax, mut ay) = points[points.len() - 1];
                for &(bx, by) in points {
                    let cross = (x - ax) * (by - ay) - (y - ay) * (bx - ax);
                    // Include the edge itself. Count shared vertices only once.
                    if cross.abs() < 1e-12 && (x - ax) * (x - bx) + (y - ay) * (y - by) <= 1e-12 {
                        return true;
                    }
                    if (ay > y) != (by > y) && (cross < 0.) == (by > ay) {
                        inside = !inside;
                    }
                    (ax, ay) = (bx, by);
                }
                inside
            }
            Shape::Text(ref label) => label
                .spans()
                .any(|[l, t, r, b]| x >= l && x <= r && y >= t && y <= b),
            Shape::Group => false,
            Shape::Rect => true,
            Shape::Ellipse => (x - 0.5).powi(2) + (y - 0.5).powi(2) <= 0.25,
            Shape::Triangle => {
                let apex = f64::from(self.size.x / 2);
                dx * h >= apex * (h - dy) && (w - dx) * h >= (w - apex) * (h - dy)
            }
        }
    }
}
pub fn pick(sprites: &[Sprite], p: Point) -> Option<usize> {
    sprites.iter().rposition(|s| s.contains(p))
}

/// Parent links and a parent-first evaluation order, independent of paint order.
pub struct Stage {
    parents: Vec<Option<usize>>,
    order: Vec<usize>,
}
impl Stage {
    pub fn new(parents: Vec<Option<usize>>) -> Result<Self, String> {
        let mut children = vec![Vec::new(); parents.len()];
        let mut order = Vec::with_capacity(parents.len());
        for (i, parent) in parents.iter().enumerate() {
            match parent {
                None => order.push(i),
                Some(p) => children.get_mut(*p).ok_or("Invalid parent index")?.push(i),
            }
        }
        let mut cursor = 0;
        while cursor < order.len() {
            order.extend_from_slice(&children[order[cursor]]);
            cursor += 1;
        }
        if order.len() != parents.len() {
            return Err("Parent cycle".into());
        }
        Ok(Self { parents, order })
    }
    /// Resolve local visibility in parent-first order without reordering layers.
    pub fn inherit_visibility(&self, visible: &mut [bool]) {
        assert_eq!(visible.len(), self.parents.len());
        for &i in &self.order {
            if let Some(parent) = self.parents[i] {
                visible[i] &= visible[parent];
            }
        }
    }
    pub fn inherit_alpha(&self, values: &mut [f64]) {
        assert_eq!(values.len(), self.parents.len());
        for &i in &self.order {
            if let Some(parent) = self.parents[i] {
                values[i] *= values[parent];
            }
        }
    }
    /// An out-of-range ancestor invalidates its subtree for this evaluation.
    pub fn compose(&self, local: &mut [Option<Affine>]) {
        assert_eq!(local.len(), self.parents.len());
        for &i in &self.order {
            if let Some(parent) = self.parents[i] {
                local[i] = local[parent].zip(local[i]).and_then(|(p, c)| p.child(c));
            }
        }
    }
    pub fn to_world(&self, sprites: &mut [Sprite]) {
        assert_eq!(sprites.len(), self.parents.len());
        for &i in &self.order {
            if let Some(parent) = self.parents[i] {
                sprites[i].pos = sprites[i].pos.offset(sprites[parent].pos);
            }
        }
    }
    pub fn route(&self, target: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors((target < self.parents.len()).then_some(target), |&i| {
            self.parents[i]
        })
    }
}
#[test]
fn routing() {
    let s = Stage::new(vec![Some(2), None, Some(1)]).unwrap();
    assert_eq!(s.route(0).collect::<Vec<_>>(), vec![0, 2, 1]);
    assert!(Stage::new(vec![Some(0)]).is_err());
    assert!(Stage::new(vec![Some(2)]).is_err());
}

#[test]
fn polygon_picking() {
    let diamond = Sprite {
        pos: Point { x: 30, y: -10 },
        size: Point { x: 200, y: 100 },
        shape: Shape::Diamond,
    };
    let star = Sprite {
        shape: Shape::Star,
        ..diamond
    };
    let hit = |x, y| {
        pick(
            &[diamond.clone(), star.clone()],
            Point {
                x: x + 30,
                y: y - 10,
            },
        )
    };
    assert_eq!(hit(100, 0), Some(1));
    assert_eq!(hit(125, 35), Some(1));
    assert_eq!(hit(100, 50), Some(1));
    assert_eq!(hit(100, 90), Some(0));
    assert_eq!(hit(50, 25), Some(0));
    assert_eq!(hit(0, 38), Some(1));
    assert_eq!(hit(0, 0), None);
    assert_eq!(hit(180, 95), None);
    for shape in [Shape::Star, Shape::Diamond] {
        let tiny = Sprite {
            shape,
            size: Point { x: 1, y: 1 },
            ..diamond
        };
        assert!(!tiny.contains(tiny.pos));
    }
}

#[test]
fn triangle_hits() {
    let triangle = Sprite {
        shape: Shape::Triangle,
        pos: Point { x: -13, y: 26 },
        size: Point { x: 5, y: 6 },
    };
    let back = Sprite {
        shape: Shape::Rect,
        ..triangle.clone()
    };
    let hit = |x, y| {
        pick(
            &[back.clone(), triangle.clone()],
            triangle.pos.offset(Point { x, y }),
        )
    };
    for (x, y) in [(2, 0), (1, 3), (3, 2), (0, 6), (5, 6)] {
        assert_eq!(hit(x, y), Some(1), "{x},{y}");
    }
    for (x, y) in [(3, 0), (3, 1), (1, 2), (4, 3), (5, 5)] {
        assert_eq!(hit(x, y), Some(0), "{x},{y}");
    }
    for (w, h) in [(1, 1), (1, 10), (2, 1), (10, 10), (7, 4)] {
        let s = Sprite {
            size: Point { x: w, y: h },
            ..triangle.clone()
        };
        for y in 0..=h {
            for x in 0..=w {
                let apex = w / 2;
                let left = apex * h - apex * y;
                let right = apex * h + (w - apex) * y;
                assert_eq!(
                    s.contains(s.pos.offset(Point { x, y })),
                    (left..=right).contains(&(x * h))
                );
            }
        }
    }
    let large = Sprite {
        pos: Point {
            x: i32::MIN,
            y: i32::MIN,
        },
        size: Point {
            x: i32::MAX,
            y: i32::MAX,
        },
        ..triangle.clone()
    };
    assert!(large.contains(Point { x: -1, y: -1 }));
    assert!(!large.contains(Point {
        x: i32::MAX,
        y: i32::MAX
    }));
}

#[test]
fn parent_first_affine_composition() {
    let stage = Stage::new(vec![Some(2), None, Some(1), None]).unwrap();
    let local = |x, y, r, s| Affine::local(Point { x, y }, r, s, 1.);
    let mut matrices = [
        local(4, 2, 0., 1.),
        local(100, 30, 90., 2.),
        local(5, 3, 0., 1.),
        Some(Affine::IDENTITY),
    ];
    stage.compose(&mut matrices);
    assert_eq!(matrices[0].unwrap().map([0., 0.]), [95., 48.]);
    matrices = [
        local(4, 2, 0., 0.5),
        local(100, 30, 0., 1024.),
        local(5, 3, 0., 2.),
        Some(Affine::IDENTITY),
    ];
    stage.compose(&mut matrices);
    assert_eq!(matrices[0], None);
    assert_eq!(matrices[2], None);
    assert_eq!(matrices[3], Some(Affine::IDENTITY));
    matrices = [
        local(0, 0, 37., 1.),
        local(0, 0, 45., 0.),
        local(0, 0, 90., 1024.),
        Some(Affine::IDENTITY),
    ];
    stage.compose(&mut matrices);
    assert!(matrices[1].unwrap().unmap([0., 0.]).is_none());
    assert!(matrices[2].is_none() && matrices[0].is_none());
    assert_eq!(matrices[3], Some(Affine::IDENTITY));
}

#[test]
fn deepest_translation_chain_matches_integer_stage() {
    let stage = Stage::new((0usize..512).map(|i| i.checked_sub(1)).collect()).unwrap();
    let pos = Point {
        x: 30000,
        y: -30000,
    };
    let mut sprites = vec![
        Sprite {
            pos,
            size: Point { x: 1, y: 1 },
            shape: Shape::Rect,
        };
        512
    ];
    let mut matrices = [Affine::local(pos, 0., 1., 1.); 512];
    stage.to_world(&mut sprites);
    stage.compose(&mut matrices);
    for (sprite, m) in sprites.iter().zip(matrices) {
        assert_eq!(
            m.unwrap().map([0., 0.]),
            [f64::from(sprite.pos.x), f64::from(sprite.pos.y)]
        );
    }
}
