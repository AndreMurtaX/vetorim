use vetorim_core::Point;
use vetorim_vector::Figure;
pub enum Input {
    Down(Point),
    Target(Point),
    Drag(Point),
    Up,
    Undo,
    Redo,
    Key(u32),
}
pub struct Frame {
    pub dirty: bool,
    pub path: Option<(Point, Point)>,
    pub background: u32,
    pub figures: Vec<Figure>,
    pub selected: Option<usize>,
    pub status: String,
}
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
pub use desktop::run;
#[cfg(not(windows))]
pub fn run(_: &str, _: impl FnMut(&[Input], u64) -> Frame) -> Result<(), String> {
    Err("A prévia gráfica requer Windows".into())
}
