use vetorim_core::Point;
pub struct Click {
    pub position: Point,
}
impl Click {
    pub fn dispatch<T>(
        &self,
        hit: impl FnOnce(Point) -> Option<usize>,
        handler: impl FnOnce(usize) -> Option<T>,
    ) -> Option<T> {
        hit(self.position).and_then(handler)
    }
}
