//! Experimental projection onto the fixed Vetorim stage. Positive Z is forward.
use crate::Figure;
use std::{
    ops::{Add, Mul, Sub},
    sync::Arc,
};
use vetorim_core::{ClosedPath, HEIGHT, Knot, Point, Shape, WIDTH};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Vector3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn dot(self, b: Self) -> f32 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }
    pub fn cross(self, b: Self) -> Self {
        Self::new(
            self.y * b.z - self.z * b.y,
            self.z * b.x - self.x * b.z,
            self.x * b.y - self.y * b.x,
        )
    }
    pub fn normalized(self) -> Option<Self> {
        let length = self.x.hypot(self.y).hypot(self.z);
        (length.is_finite() && length > 0.)
            .then(|| Self::new(self.x / length, self.y / length, self.z / length))
    }
    fn valid(self) -> bool {
        [self.x, self.y, self.z].iter().all(|v| v.abs() <= 100_000.)
    }
    fn rotate_x(self, (s, c): (f32, f32)) -> Self {
        Self::new(self.x, self.y * c - self.z * s, self.z * c + self.y * s)
    }
    fn rotate_y(self, (s, c): (f32, f32)) -> Self {
        Self::new(self.x * c + self.z * s, self.y, self.z * c - self.x * s)
    }
    fn rotate_z(self, (s, c): (f32, f32)) -> Self {
        Self::new(self.x * c - self.y * s, self.y * c + self.x * s, self.z)
    }
}
impl Add for Vector3 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}
impl Sub for Vector3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}
impl Mul<f32> for Vector3 {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        Self::new(self.x * k, self.y * k, self.z * k)
    }
}

/// Local scale, then X, Y and Z rotation in radians, then world translation.
#[derive(Debug, Clone, Copy)]
pub struct Transform3D {
    pub position: Vector3,
    pub rotation: Vector3,
    pub scale: Vector3,
}
impl Default for Transform3D {
    fn default() -> Self {
        Self {
            position: Vector3::default(),
            rotation: Vector3::default(),
            scale: Vector3::new(1., 1., 1.),
        }
    }
}
impl Transform3D {
    pub fn apply(&self, p: Vector3) -> Vector3 {
        let r = self.rotation;
        Vector3::new(p.x * self.scale.x, p.y * self.scale.y, p.z * self.scale.z)
            .rotate_x(r.x.sin_cos())
            .rotate_y(r.y.sin_cos())
            .rotate_z(r.z.sin_cos())
            + self.position
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Camera3D {
    pub position: Vector3,
    pitch: (f32, f32),
    yaw: (f32, f32),
    roll: (f32, f32),
    focal: f32,
    near: f32,
}
impl Camera3D {
    /// Focal length in stage pixels. Near distance in world units.
    pub fn new(
        position: Vector3,
        rotation: Vector3,
        focal: f32,
        near: f32,
    ) -> Result<Self, String> {
        if !position.valid()
            || !rotation.valid()
            || !(0.01..=100_000.).contains(&near)
            || !(0.01..=100_000.).contains(&focal)
        {
            return Err("Invalid camera parameters".into());
        }
        Ok(Self {
            position,
            pitch: (-rotation.x).sin_cos(),
            yaw: (-rotation.y).sin_cos(),
            roll: (-rotation.z).sin_cos(),
            focal,
            near,
        })
    }
    pub fn view(&self, p: Vector3) -> Vector3 {
        (p - self.position)
            .rotate_z(self.roll)
            .rotate_y(self.yaw)
            .rotate_x(self.pitch)
    }
    pub fn project(&self, p: Vector3) -> Option<Point> {
        self.screen(self.view(p))
    }
    pub fn screen(&self, v: Vector3) -> Option<Point> {
        if v.z < self.near || !v.valid() {
            return None;
        }
        let scale = self.focal / v.z;
        let x = (WIDTH / 2) as f32 + scale * v.x;
        let y = (HEIGHT / 2) as f32 - scale * v.y;
        (x.abs() <= 1_000_000. && y.abs() <= 1_000_000.).then(|| Point {
            x: x.round() as i32,
            y: y.round() as i32,
        })
    }
    /// Clip a convex polygon in camera space before dividing by depth.
    pub fn outline(&self, face: &[Vector3]) -> Vec<Point> {
        let Some(&last) = face.last() else {
            return vec![];
        };
        let mut prev = last;
        let mut out = Vec::with_capacity(face.len() + 2);
        for &v in face {
            if !prev.valid() || !v.valid() {
                return vec![];
            }
            if (prev.z < self.near) != (v.z < self.near) {
                let mut edge = prev + (v - prev) * ((self.near - prev.z) / (v.z - prev.z));
                edge.z = self.near;
                let Some(p) = self.screen(edge) else {
                    return vec![];
                };
                out.push(p);
            }
            if v.z >= self.near {
                let Some(p) = self.screen(v) else {
                    return vec![];
                };
                out.push(p);
            }
            prev = v;
        }
        out.dedup();
        if out.len() > 1 && out.first() == out.last() {
            out.pop();
        }
        out
    }
}

/// Indexed triangles. Two-sided, flat color per face.
#[derive(Debug)]
pub struct Mesh3D {
    closed: bool,
    vertices: Vec<Vector3>,
    faces: Vec<([usize; 3], u32)>,
}
impl Mesh3D {
    /// Centered unit cube. Colors are ordered -Z, +X, +Z, -X, +Y, -Y.
    pub fn cube(colors: [u32; 6]) -> Result<Self, String> {
        let vertices = [
            (-1, -1, -1),
            (1, -1, -1),
            (1, 1, -1),
            (-1, 1, -1),
            (-1, -1, 1),
            (1, -1, 1),
            (1, 1, 1),
            (-1, 1, 1),
        ]
        .map(|(x, y, z)| Vector3::new(x as f32, y as f32, z as f32) * 0.5);
        let mut faces = Vec::with_capacity(12);
        for ([a, b, c, d], color) in [
            [0, 3, 2, 1],
            [1, 2, 6, 5],
            [4, 5, 6, 7],
            [0, 4, 7, 3],
            [3, 7, 6, 2],
            [0, 1, 5, 4],
        ]
        .into_iter()
        .zip(colors)
        {
            faces.extend([([a, b, c], color), ([a, c, d], color)]);
        }
        let mut cube = Self::new(vertices.to_vec(), faces)?;
        cube.closed = true;
        Ok(cube)
    }

    pub fn new(vertices: Vec<Vector3>, faces: Vec<([usize; 3], u32)>) -> Result<Self, String> {
        if vertices.is_empty()
            || vertices.len() > 1536
            || faces.is_empty()
            || faces.len() > 512
            || !vertices.iter().all(|v| v.valid())
        {
            return Err("Invalid mesh size or coordinates".into());
        }
        for &([a, b, c], color) in &faces {
            if a >= vertices.len()
                || b >= vertices.len()
                || c >= vertices.len()
                || color > 0xffffff
                || (vertices[b] - vertices[a])
                    .cross(vertices[c] - vertices[a])
                    .normalized()
                    .is_none()
            {
                return Err("Invalid triangle or color".into());
            }
        }
        Ok(Self {
            closed: false,
            vertices,
            faces,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Instance3D {
    pub mesh: Arc<Mesh3D>,
    pub transform: Transform3D,
}
#[derive(Default, Debug)]
pub struct Scene3D {
    pub objects: Vec<Instance3D>,
}
impl Scene3D {
    /// Stable painter order by mean depth. Intersecting triangles require manual subdivision.
    pub fn figures(&self, camera: &Camera3D) -> Result<Vec<Figure>, String> {
        Ok(self.faces(camera)?.into_iter().map(|(_, f)| f).collect())
    }

    /// Return the last painted instance at this stage point, including polygon edges.
    pub fn pick(&self, camera: &Camera3D, point: Point) -> Result<Option<usize>, String> {
        if !(0..WIDTH).contains(&point.x) || !(0..HEIGHT).contains(&point.y) {
            return Ok(None);
        }
        Ok(self
            .faces(camera)?
            .into_iter()
            .rev()
            .find_map(|(index, face)| {
                let x = f64::from(point.x - face.pos.x) / f64::from(face.size.x);
                let y = f64::from(point.y - face.pos.y) / f64::from(face.size.y);
                if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
                    return None;
                }
                let edges = face.shape.contour();
                let mut previous = *edges.last()?;
                let mut inside = false;
                for &(bx, by) in edges {
                    let (ax, ay) = previous;
                    let cross = (x - ax) * (by - ay) - (y - ay) * (bx - ax);
                    if cross.abs() < 1e-12 && (x - ax) * (x - bx) + (y - ay) * (y - by) <= 1e-12 {
                        return Some(index);
                    }
                    if (ay > y) != (by > y) && (cross < 0.) == (by > ay) {
                        inside = !inside;
                    }
                    previous = (bx, by);
                }
                inside.then_some(index)
            }))
    }

    fn faces(&self, camera: &Camera3D) -> Result<Vec<(usize, Figure)>, String> {
        let mut sorted = Vec::new();
        let mut budget = 512;
        for (index, item) in self.objects.iter().enumerate() {
            let mesh = &item.mesh;
            let t = item.transform;
            if !t.position.valid()
                || !t.rotation.valid()
                || !t.scale.valid()
                || [t.scale.x, t.scale.y, t.scale.z].contains(&0.)
            {
                return Err("Invalid object transform".into());
            }
            if mesh.faces.len() > budget {
                return Err("Scene exceeds 512 triangles".into());
            }
            budget -= mesh.faces.len();
            let points: Vec<_> = mesh
                .vertices
                .iter()
                .map(|&v| camera.view(item.transform.apply(v)))
                .collect();
            if !points.iter().all(|v| v.valid()) {
                return Err("Invalid camera-space coordinates".into());
            }
            for &(indices, color) in &mesh.faces {
                let tri = indices.map(|i| points[i]);
                if mesh.closed {
                    let [a, b, c] = tri;
                    let scale = item.transform.scale;
                    let mirrored = scale.x.is_sign_negative()
                        ^ scale.y.is_sign_negative()
                        ^ scale.z.is_sign_negative();
                    if ((b - a).cross(c - a).dot(a) >= 0.) != mirrored {
                        continue;
                    }
                }
                let outline = camera.outline(&tri);
                if let Some(f) = polygon(&outline, color) {
                    sorted.push((tri[0].z + tri[1].z + tri[2].z, (index, f)));
                }
            }
        }
        sorted.sort_by(|a, b| b.0.total_cmp(&a.0));
        Ok(sorted.into_iter().map(|(_, f)| f).collect())
    }
}

// Oversized paths exceed the tessellator limit. Intersect with each viewport
// boundary in floating point and quantize only after the final edge.
fn viewport(points: &[Point]) -> Vec<Point> {
    let mut vertices: Vec<_> = points
        .iter()
        .map(|p| [f64::from(p.x), f64::from(p.y)])
        .collect();
    for (axis, limit, low) in [
        (0, 0., true),
        (0, f64::from(WIDTH), false),
        (1, 0., true),
        (1, f64::from(HEIGHT), false),
    ] {
        let Some(&last) = vertices.last() else { break };
        let mut a = last;
        let inside = |p: [f64; 2]| {
            if low {
                p[axis] >= limit
            } else {
                p[axis] <= limit
            }
        };
        let mut next = Vec::new();
        for b in vertices {
            if inside(a) != inside(b) {
                let t = (limit - a[axis]) / (b[axis] - a[axis]);
                let other = 1 - axis;
                let mut hit = [limit; 2];
                hit[other] = a[other] + t * (b[other] - a[other]);
                next.push(hit);
            }
            if inside(b) {
                next.push(b);
            }
            a = b;
        }
        vertices = next;
    }
    let mut out: Vec<_> = vertices
        .iter()
        .map(|p| Point {
            x: p[0].round() as i32,
            y: p[1].round() as i32,
        })
        .collect();
    out.dedup();
    if out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    out
}

/// Build a stage path from projected integer coordinates. Skip collapsed or invisible faces.
pub fn polygon(points: &[Point], rgb: u32) -> Option<Figure> {
    if !(3..=32).contains(&points.len()) || rgb > 0xffffff {
        return None;
    }
    let left = points.iter().map(|p| p.x).min()?;
    let right = points.iter().map(|p| p.x).max()?;
    let top = points.iter().map(|p| p.y).min()?;
    let bottom = points.iter().map(|p| p.y).max()?;
    if right.saturating_sub(left) > 10000 || bottom.saturating_sub(top) > 10000 {
        return polygon(&viewport(points), rgb);
    }
    let (w, h) = (right - left, bottom - top);
    if w == 0 || h == 0 || right < 0 || bottom < 0 || left >= WIDTH || top >= HEIGHT {
        return None;
    }
    let grid = |d: i32, n: i32| (i64::from(d) * 10000 / i64::from(n)) as i32;
    let knots = points
        .iter()
        .map(|p| {
            Knot::corner(Point {
                x: grid(p.x - left, w),
                y: grid(p.y - top, h),
            })
        })
        .collect();
    Some(Figure {
        shape: Shape::Path(ClosedPath::new(knots).ok()?),
        pos: Point { x: left, y: top },
        size: Point { x: w, y: h },
        rgb,
        alpha: 255,
        gradient: None,
        transform: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn camera() -> Camera3D {
        Camera3D::new(Vector3::default(), Vector3::default(), 100., 1.).unwrap()
    }
    fn v(x: f32, y: f32, z: f32) -> Vector3 {
        Vector3::new(x, y, z)
    }
    fn instance(z: f32, color: u32) -> Instance3D {
        Instance3D {
            mesh: Mesh3D::new(
                vec![v(-1., 0., 0.), v(1., 0., 0.), v(0., 1., 0.)],
                vec![([0, 1, 2], color)],
            )
            .unwrap()
            .into(),
            transform: Transform3D {
                position: v(0., 0., z),
                ..Default::default()
            },
        }
    }
    #[test]
    fn pick_uses_painted_contours_and_stable_order() {
        let mut scene = Scene3D {
            objects: vec![instance(2., 1), instance(4., 2)],
        };
        let pick = |scene: &Scene3D, x, y| scene.pick(&camera(), Point { x, y }).unwrap();
        assert_eq!(pick(&scene, 450, 260), Some(0));
        assert_eq!(pick(&scene, 402, 222), None);
        assert_eq!(pick(&scene, 450, 220), Some(0));
        scene.objects[1] = instance(2., 2);
        assert_eq!(pick(&scene, 450, 260), Some(1));
        scene.objects[1] = instance(0.5, 2);
        assert_eq!(pick(&scene, 450, 260), Some(0));
        assert_eq!(pick(&scene, -1, 260), None);
        assert_eq!(pick(&scene, 900, 260), None);
        scene.objects[0].transform.scale.x = 0.;
        assert!(scene.pick(&camera(), Point { x: 450, y: 260 }).is_err());
    }

    #[test]
    fn vector_and_camera_inverse() {
        let x = v(1., 0., 0.);
        let y = v(0., 1., 0.);
        assert_eq!(x.dot(y), 0.);
        assert_eq!(x.cross(y), v(0., 0., 1.));
        assert_eq!((x * 5.).normalized(), Some(x));
        assert_eq!(Vector3::default().normalized(), None);
        let t = Transform3D {
            position: v(-8., 1., 5.),
            rotation: v(0.3, -1.2, 0.7),
            scale: v(2., 3., 4.),
        };
        let lens = Camera3D::new(t.position, t.rotation, 100., 1.).unwrap();
        let delta = lens.view(t.apply(v(1., 2., 3.))) - v(2., 6., 12.);
        assert!(delta.dot(delta) < 1e-9);
        assert_eq!(
            lens.project(t.apply(v(0., 0., 1.))),
            Some(Point { x: 450, y: 270 })
        );
    }
    #[test]
    fn projection_and_near_cut() {
        let lens = camera();
        assert_eq!(lens.project(v(1., 1., 1.)), Some(Point { x: 550, y: 170 }));
        assert_eq!(lens.project(v(1., 1., 2.)), Some(Point { x: 500, y: 220 }));
        assert_eq!(lens.project(v(0., 0., 0.999)), None);
        assert_eq!(
            lens.outline(&[v(0., 1., 0.), v(-1., 0., 2.), v(1., 0., 2.)])
                .len(),
            4
        );
        assert!(lens.outline(&[v(0., 1., 0.); 3]).is_empty());
    }
    #[test]
    fn rejects_invalid_input() {
        assert!(Camera3D::new(Vector3::default(), Vector3::default(), f32::NAN, 1.).is_err());
        assert!(Camera3D::new(Vector3::default(), Vector3::default(), 2., 0.).is_err());
        for tri in [[0, 1, 3], [1, 1, 2], [0, 1, 2]] {
            assert!(
                Mesh3D::new(
                    vec![v(0., 1., 0.), v(0., 2., 0.), v(0., 3., 0.)],
                    vec![(tri, 1)]
                )
                .is_err()
            );
        }
        let mut scene = Scene3D {
            objects: vec![instance(3., 1)],
        };
        scene.objects[0].transform.position.x = f32::INFINITY;
        assert!(scene.figures(&camera()).is_err());
        assert!(Mesh3D::cube([0x1000000; 6]).is_err());
    }
    #[test]
    fn oversized_triangle_survives_tessellation() {
        let vertices = vec![v(-51., 0., 1.), v(51., 0., 1.), v(0., 1., 1.)];
        let raw = camera().outline(&vertices);
        let direct = polygon(&raw, 1).unwrap();
        assert_eq!(direct.size.x, WIDTH);
        let scene = Scene3D {
            objects: vec![Instance3D {
                mesh: Mesh3D::new(vertices, vec![([0, 1, 2], 1)]).unwrap().into(),
                transform: Transform3D::default(),
            }],
        };
        let figures = scene.figures(&camera()).unwrap();
        assert_eq!(figures.len(), 1);
        let mut cache = vetorim_vector::GeometryCache::default();
        cache.assemble(&figures).unwrap();
        cache.assemble(&[direct]).unwrap();
    }

    #[test]
    fn stable_depth_and_budget() {
        let mut scene = Scene3D {
            objects: vec![
                instance(3., 1),
                instance(5., 2),
                instance(5., 3),
                instance(-1., 4),
            ],
        };
        let colors: Vec<_> = scene
            .figures(&camera())
            .unwrap()
            .iter()
            .map(|f| f.rgb)
            .collect();
        assert_eq!(colors, [2, 3, 1]);
        scene.objects = vec![instance(3., 1); 512];
        assert_eq!(scene.figures(&camera()).unwrap().len(), 512);
        scene.objects.push(instance(3., 2));
        assert!(scene.figures(&camera()).is_err());
    }
    #[test]
    fn cube_culls_hidden_faces_even_after_reflection() {
        let mut scene = Scene3D {
            objects: vec![Instance3D {
                mesh: Mesh3D::cube([1, 2, 3, 4, 5, 6]).unwrap().into(),
                transform: Transform3D {
                    position: v(0., 0., 4.),
                    ..Default::default()
                },
            }],
        };
        for (z, rgb) in [(1., 1), (-1., 3)] {
            scene.objects[0].transform.scale.z = z;
            let faces = scene.figures(&camera()).unwrap();
            assert_eq!(faces.len(), 2);
            assert!(faces.iter().all(|f| f.rgb == rgb));
        }
    }
}
