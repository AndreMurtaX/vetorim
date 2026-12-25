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
#[serde(rename_all = "lowercase", try_from = "String")]
pub enum Shape {
    Rect,
    Ellipse,
    Triangle,
    Diamond,
    Star,
}

impl TryFrom<String> for Shape {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "rect" => Ok(Self::Rect),
            "ellipse" => Ok(Self::Ellipse),
            "triangle" => Ok(Self::Triangle),
            "diamond" => Ok(Self::Diamond),
            "star" => Ok(Self::Star),
            _ => Err("Expected rect, ellipse, triangle, diamond or star"),
        }
    }
}
impl Shape {
    /// Normalized clockwise contours for the polygon tools.
    pub fn contour(self) -> &'static [(f64, f64)] {
        match self {
            Shape::Diamond => &[(0.5, 0.), (1., 0.5), (0.5, 1.), (0., 0.5)],
            Shape::Star => &[
                (0.5, 0.),
                (0.625, 0.35),
                (1., 0.38),
                (0.71, 0.61),
                (0.81, 1.),
                (0.5, 0.775),
                (0.19, 1.),
                (0.29, 0.61),
                (0., 0.38),
                (0.375, 0.35),
            ],
            Shape::Rect | Shape::Ellipse | Shape::Triangle => &[],
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase", try_from = "String")]
pub enum Arrow {
    Left,
    Up,
    Right,
    Down,
}
impl TryFrom<String> for Arrow {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}
impl std::str::FromStr for Arrow {
    type Err = &'static str;
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "left" => Ok(Self::Left),
            "up" => Ok(Self::Up),
            "right" => Ok(Self::Right),
            "down" => Ok(Self::Down),
            _ => Err("Expected left, up, right or down"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase", try_from = "String")]
pub enum Easing {
    #[default]
    Smooth,
    Linear,
}
impl TryFrom<String> for Easing {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "linear" => Ok(Self::Linear),
            "smooth" => Ok(Self::Smooth),
            _ => Err("Expected smooth or linear easing"),
        }
    }
}
impl Easing {
    pub fn is_smooth(&self) -> bool {
        *self == Self::Smooth
    }
}
