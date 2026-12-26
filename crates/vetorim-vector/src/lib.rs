use vetorim_core::{Point, Shape};
#[derive(Clone, PartialEq, Eq)]
pub struct Figure {
    /// Complete local-to-stage matrix when integer translation alone is insufficient.
    pub transform: Option<vetorim_core::Affine>,
    pub pos: Point,
    pub size: Point,
    pub shape: Shape,
    pub rgb: u32,
    pub gradient: Option<vetorim_core::Gradient<u32>>,
    pub alpha: u8,
}
impl Figure {
    fn vertex(&self, x: f32, y: f32) -> ([f32; 2], u32) {
        let point = match self.transform {
            Some(m) => m.map([f64::from(x), f64::from(y)]).map(|v| v as f32),
            None => [x + self.pos.x as f32, y + self.pos.y as f32],
        };
        // Interpolate in local coordinates before the stage transform.
        let rgb = if let Some(fill) = self.gradient {
            let t = match fill.axis {
                vetorim_core::GradientAxis::Horizontal => x / self.size.x as f32,
                vetorim_core::GradientAxis::Vertical => y / self.size.y as f32,
            }
            .clamp(0., 1.);
            [0, 8, 16].into_iter().fold(0u32, |color, shift| {
                let channel = |c: u32| ((c >> shift) & 255u32) as f32;
                let a = channel(self.rgb);
                color | (((a + (channel(fill.end) - a) * t).round() as u32) << shift)
            })
        } else {
            self.rgb & 0xffffff
        };
        (point, (u32::from(self.alpha) << 24) | rgb)
    }
    pub fn selection_box(&self) -> (Point, Point) {
        if let Some(b) = self.transform.and_then(|m| m.bounds(self.size)) {
            (
                Point {
                    x: b.min[0].floor() as i32,
                    y: b.min[1].floor() as i32,
                },
                Point {
                    x: b.max[0].ceil() as i32,
                    y: b.max[1].ceil() as i32,
                },
            )
        } else {
            (self.pos, self.pos.offset(self.size))
        }
    }
    pub fn triangle(&self) -> [Point; 3] {
        let p = self.pos;
        let s = self.size;
        [
            Point {
                x: p.x + s.x / 2,
                y: p.y,
            },
            Point {
                x: p.x,
                y: p.y + s.y,
            },
            p.offset(s),
        ]
    }
}

use lyon::{
    math::{Angle, point, vector},
    path::{Path, Winding},
    tessellation::{BuffersBuilder, FillOptions, FillTessellator, FillVertex, VertexBuffers},
};

/// Ordered triangles with straight ARGB colors in stage coordinates. The renderer owns GPU packing.
pub type Mesh = VertexBuffers<([f32; 2], u32), u32>;

pub fn tessellate(figures: &[Figure]) -> Result<Mesh, String> {
    let mut mesh = Mesh::new();
    let mut tess = FillTessellator::new();
    let options = FillOptions::default().with_tolerance(0.15);
    for f in figures {
        let (w, h) = (f.size.x as f32, f.size.y as f32);
        if w <= 0. || h <= 0. || w > 10000. || h > 10000. {
            return Err("Invalid figure dimensions".into());
        }
        let mut path = Path::builder();
        match f.shape {
            Shape::Group => continue,
            Shape::Text(ref label) => {
                for [l, t, r, b] in label.spans() {
                    let (l, t, r, b) = (l as f32 * w, t as f32 * h, r as f32 * w, b as f32 * h);
                    let i = mesh.vertices.len() as u32;
                    mesh.vertices
                        .extend([[l, t], [r, t], [r, b], [l, b]].map(|[x, y]| f.vertex(x, y)));
                    mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
                }
                continue;
            }
            Shape::Ellipse => path.add_ellipse(
                point(w / 2., h / 2.),
                vector(w / 2., h / 2.),
                Angle::zero(),
                Winding::Positive,
            ),
            Shape::Rect => {
                path.begin(point(0., 0.));
                path.line_to(point(w, 0.));
                path.line_to(point(w, h));
                path.line_to(point(0., h));
                path.close();
            }
            Shape::Diamond | Shape::Star | Shape::Path(_) => {
                let points = f.shape.contour();
                let scale = |(x, y): (f64, f64)| point(x as f32 * w, y as f32 * h);
                path.begin(scale(points[0]));
                for &p in &points[1..] {
                    path.line_to(scale(p));
                }
                path.close();
            }
            Shape::Triangle => {
                path.begin(point((f.size.x / 2) as f32, 0.));
                path.line_to(point(0., h));
                path.line_to(point(w, h));
                path.close();
            }
        }
        let mut output = BuffersBuilder::new(&mut mesh, |vertex: FillVertex| {
            let p = vertex.position();
            f.vertex(p.x, p.y)
        });
        tess.tessellate_path(&path.build(), &options, &mut output)
            .map_err(|e| format!("Tessellation failed: {e:?}"))?;
    }
    Ok(mesh)
}

/// One local mesh per visible layer. Position and color are applied during assembly.
#[derive(Default)]
pub struct GeometryCache {
    layers: Vec<(Shape, Point, Mesh)>,
    #[cfg(test)]
    builds: usize,
}
impl GeometryCache {
    pub fn assemble(&mut self, figures: &[Figure]) -> Result<Mesh, String> {
        if figures.len() > 512 {
            return Err("Too many stage figures".into());
        }
        self.layers.truncate(figures.len());
        let mut result = Mesh::new();
        for (slot, f) in figures.iter().enumerate() {
            if !self
                .layers
                .get(slot)
                .is_some_and(|(shape, size, _)| *shape == f.shape && *size == f.size)
            {
                let local = tessellate(&[Figure {
                    gradient: None,
                    transform: None,
                    pos: Point::default(),
                    rgb: 0,
                    ..f.clone()
                }])?;
                let entry = (f.shape.clone(), f.size, local);
                if slot == self.layers.len() {
                    self.layers.push(entry);
                } else {
                    self.layers[slot] = entry;
                }
                #[cfg(test)]
                {
                    self.builds += 1;
                }
            }
            let local = &self.layers[slot].2;
            let offset = result.vertices.len() as u32;
            result
                .vertices
                .extend(local.vertices.iter().map(|&([x, y], _)| f.vertex(x, y)));
            result
                .indices
                .extend(local.indices.iter().map(|i| offset + i));
        }
        Ok(result)
    }
}
#[test]
fn local_mesh_reuse() {
    let mut cache = GeometryCache::default();
    let mut figures = vec![
        Figure {
            gradient: None,
            transform: None,
            alpha: 255,
            shape: Shape::Ellipse,
            pos: Point { x: 80, y: 34 },
            size: Point { x: 121, y: 95 },
            rgb: 0x334455,
        };
        2
    ];
    for n in 0..20 {
        figures[0].pos.x += 1;
        figures[1].rgb = n;
        figures[1].gradient = (n % 3 != 0).then_some(vetorim_core::Gradient {
            axis: if n % 2 == 0 {
                vetorim_core::GradientAxis::Horizontal
            } else {
                vetorim_core::GradientAxis::Vertical
            },
            end: 0xeeaadd - n,
        });
        figures[0].alpha = n as u8;
        figures[1].transform =
            vetorim_core::Affine::local(figures[1].pos, f64::from(n) * 3., -1.5, 0.75);
        let expected = tessellate(&figures).unwrap();
        let actual = cache.assemble(&figures).unwrap();
        assert_eq!(expected.vertices, actual.vertices);
        assert_eq!(expected.indices, actual.indices);
    }
    assert_eq!(cache.builds, 2);
    figures[0].shape = Shape::Triangle;
    figures[1].size.x = 40;
    cache.assemble(&figures).unwrap();
    assert_eq!(cache.builds, 4);
    figures[1].size.x = 0;
    assert!(cache.assemble(&figures).is_err());
    figures[1].size.x = 40;
    figures.swap(0, 1);
    assert_eq!(
        cache.assemble(&figures).unwrap().vertices,
        tessellate(&figures).unwrap().vertices
    );
    assert!(cache.assemble(&vec![figures[0].clone(); 513]).is_err());
    cache.assemble(&[]).unwrap();
    assert!(cache.layers.is_empty());
}
#[test]
fn mesh_geometry_and_order() {
    assert!(tessellate(&[]).unwrap().indices.is_empty());
    let figures = [Shape::Rect, Shape::Ellipse, Shape::Triangle].map(|shape| Figure {
        gradient: None,
        transform: None,
        alpha: 255,
        pos: Point { x: -10, y: 5 },
        size: Point { x: 81, y: 40 },
        shape: shape.clone(),
        rgb: match shape {
            Shape::Rect => 1,
            Shape::Ellipse => 2,
            Shape::Triangle => 3,
            Shape::Text(_) | Shape::Group | Shape::Star | Shape::Diamond | Shape::Path(_) => {
                unreachable!()
            }
        },
    });
    let mesh = tessellate(&figures).unwrap();
    let mut area = [0.; 4];
    let mut previous = 0;
    assert_eq!(mesh.indices.len() % 3, 0);
    for tri in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[i as usize]);
        assert_eq!((a.1, b.1), (b.1, c.1));
        assert!(a.1 >= previous);
        previous = a.1;
        for ([x, y], _) in [a, b, c] {
            assert!((-10.2..=71.2).contains(&x) && (4.8..=45.2).contains(&y));
        }
        area[(a.1 & 0xffffff) as usize] +=
            ((b.0[0] - a.0[0]) * (c.0[1] - a.0[1]) - (c.0[0] - a.0[0]) * (b.0[1] - a.0[1])).abs()
                / 2.;
    }
    assert_eq!(area[1], 3240.);
    assert!((area[2] - 810. * std::f32::consts::PI).abs() < 30.);
    assert_eq!(area[3], 1620.);
}

#[test]
fn polygon_mesh_reuse() {
    let mut cache = GeometryCache::default();
    for (i, shape) in [Shape::Diamond, Shape::Star].into_iter().enumerate() {
        let mut f = Figure {
            gradient: None,
            transform: None,
            alpha: 255,
            shape,
            pos: Point::default(),
            size: Point { x: 1, y: 1 },
            rgb: 1,
        };
        assert_eq!(
            cache
                .assemble(std::slice::from_ref(&f))
                .unwrap()
                .indices
                .len(),
            [6, 24][i]
        );
        f.pos.x = 42;
        f.rgb = 2;
        assert_eq!(
            cache.assemble(std::slice::from_ref(&f)).unwrap().vertices,
            tessellate(std::slice::from_ref(&f)).unwrap().vertices
        );
        assert_eq!(cache.builds, i + 1);
    }
}

#[test]
fn path_control_edit_invalidates_mesh() {
    use vetorim_core::{ClosedPath, Knot, PathPart};
    let path = ClosedPath::new(
        [
            Point { x: 0, y: 0 },
            Point { x: 10000, y: 0 },
            Point { x: 0, y: 10000 },
        ]
        .map(Knot::corner)
        .to_vec(),
    )
    .unwrap();
    let mut fig = Figure {
        gradient: None,
        transform: None,
        pos: Point::default(),
        size: Point { x: 200, y: 100 },
        shape: Shape::Path(path.clone()),
        alpha: 255,
        rgb: 1,
    };
    let mut cache = GeometryCache::default();
    let first = cache.assemble(std::slice::from_ref(&fig)).unwrap();
    fig.shape = Shape::Path(
        path.edited(1, PathPart::Outgoing, Point { x: 10000, y: 10000 })
            .unwrap(),
    );
    let curved = cache.assemble(std::slice::from_ref(&fig)).unwrap();
    assert_ne!(first.vertices, curved.vertices);
    assert_eq!(
        curved.vertices,
        tessellate(std::slice::from_ref(&fig)).unwrap().vertices
    );
    fig.pos.x = 20;
    cache.assemble(&[fig]).unwrap();
    assert_eq!(cache.builds, 2);
}
