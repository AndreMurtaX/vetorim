use vetorim_core::{Point, Shape};
#[derive(Clone, Copy)]
pub struct Figure {
    pub pos: Point,
    pub size: Point,
    pub shape: Shape,
    pub rgb: u32,
}
impl Figure {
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
