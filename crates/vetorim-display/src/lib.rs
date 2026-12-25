use vetorim_core::{Point, Shape};
#[derive(Clone, Copy)]
pub struct Sprite {
    pub pos: Point,
    pub size: Point,
    pub shape: Shape,
}
impl Sprite {
    pub fn contains(&self, p: Point) -> bool {
        let x = (p.x - self.pos.x) as f64 / self.size.x as f64;
        let y = (p.y - self.pos.y) as f64 / self.size.y as f64;
        if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
            return false;
        }
        match self.shape {
            Shape::Diamond | Shape::Star => {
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
            Shape::Rect => true,
            Shape::Ellipse => (x - 0.5).powi(2) + (y - 0.5).powi(2) <= 0.25,
            Shape::Triangle => (2.0 * x - 1.0).abs() <= y,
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
            &[diamond, star],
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
