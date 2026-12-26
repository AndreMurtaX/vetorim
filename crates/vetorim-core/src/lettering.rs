//! Built-in five-column display lettering, with one column between glyphs.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct Lettering(String);

impl TryFrom<String> for Lettering {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.len() > 48 || value.trim().is_empty() || value.bytes().any(|c| glyph(c).is_none())
        {
            return Err(
                "Expected 1 to 48 characters with visible lettering: A-Z 0-9 space . , ! ? : + - /",
            );
        }
        Ok(Self(value))
    }
}
impl Lettering {
    pub fn as_str(&self) -> &str {
        &self.0
    }
    /// Normalized left, top, right and bottom edges of each horizontal run.
    pub fn spans(&self) -> impl Iterator<Item = [f64; 4]> + '_ {
        let width = (6 * self.0.len() - 1) as f64;
        self.0.bytes().enumerate().flat_map(move |(i, c)| {
            glyph(c)
                .expect("validated lettering")
                .into_iter()
                .enumerate()
                .flat_map(move |(row, bits)| {
                    let mut x = 0;
                    std::iter::from_fn(move || {
                        let painted = |x| x < 5 && bits & (16u8 >> x) != 0;
                        while x < 5 && !painted(x) {
                            x += 1;
                        }
                        if x == 5 {
                            return None;
                        }
                        let left = x;
                        while painted(x) {
                            x += 1;
                        }
                        Some([
                            (6 * i + left) as f64 / width,
                            row as f64 / 7.,
                            (6 * i + x) as f64 / width,
                            (row + 1) as f64 / 7.,
                        ])
                    })
                })
        })
    }
}
fn glyph(c: u8) -> Option<[u8; 7]> {
    Some(match c {
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [15, 16, 16, 16, 16, 16, 15],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [15, 16, 16, 23, 17, 17, 14],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [31, 4, 4, 4, 4, 4, 31],
        b'J' => [7, 2, 2, 2, 2, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 25, 21, 19, 19, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 21, 10],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b'0' => [14, 17, 19, 21, 25, 17, 14],
        b'1' => [4, 12, 4, 4, 4, 4, 14],
        b'2' => [14, 17, 1, 2, 4, 8, 31],
        b'3' => [30, 1, 1, 14, 1, 1, 30],
        b'4' => [2, 6, 10, 18, 31, 2, 2],
        b'5' => [31, 16, 16, 30, 1, 1, 30],
        b'6' => [14, 16, 16, 30, 17, 17, 14],
        b'7' => [31, 1, 2, 4, 8, 8, 8],
        b'8' => [14, 17, 17, 14, 17, 17, 14],
        b'9' => [14, 17, 17, 15, 1, 1, 14],
        b' ' => [0; 7],
        b'.' => [0, 0, 0, 0, 0, 0, 4],
        b',' => [0, 0, 0, 0, 0, 4, 8],
        b'!' => [4, 4, 4, 4, 4, 0, 4],
        b'?' => [14, 17, 1, 2, 4, 0, 4],
        b':' => [0, 0, 4, 0, 4, 0, 0],
        b'+' => [0, 4, 4, 31, 4, 4, 0],
        b'-' => [0, 0, 0, 31, 0, 0, 0],
        b'/' => [1, 1, 2, 4, 8, 16, 16],
        _ => return None,
    })
}
