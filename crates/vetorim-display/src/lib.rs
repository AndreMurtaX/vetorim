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
            Shape::Rect => true,
            Shape::Ellipse => (x - 0.5).powi(2) + (y - 0.5).powi(2) <= 0.25,
            Shape::Triangle => (2.0 * x - 1.0).abs() <= y,
        }
    }
}
pub fn pick(sprites: &[Sprite], p: Point) -> Option<usize> {
    sprites.iter().rposition(|s| s.contains(p))
}
