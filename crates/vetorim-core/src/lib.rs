use serde::{Deserialize, Serialize};
pub const WIDTH: i32 = 900;
pub const HEIGHT: i32 = 540;
pub type Id = String;
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub fn offset(self, d: Self) -> Self {
        Self {
            x: self.x + d.x,
            y: self.y + d.y,
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    Rect,
    Ellipse,
    Triangle,
}
