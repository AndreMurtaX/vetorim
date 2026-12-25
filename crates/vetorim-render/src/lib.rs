pub mod bitmap;
use vetorim_core::Point;
use vetorim_vector::Figure;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Down(Point),
    Target(Point),
    TargetDrag(Point),
    Drag(Point),
    Up,
    New,
    Open,
    Capture,
    Undo,
    Redo,
    Key(u32),
    Arrow(vetorim_core::Arrow),
    Resize(vetorim_core::Arrow),
    ShiftKey(u32),
}
pub type Menus = &'static [(&'static str, &'static [(&'static str, Input)])];
pub struct Frame {
    pub dirty: bool,
    pub active_point: Option<Point>,
    pub path: Option<Vec<Point>>,
    pub background: u32,
    pub figures: Vec<Figure>,
    pub selected: Option<usize>,
    pub status: String,
}
#[cfg(windows)]
mod desktop;
#[cfg(any(target_os = "linux", test))]
mod guides;
#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(windows)]
pub use desktop::{choose_color, choose_output, choose_source, run_with_menus};
#[cfg(not(windows))]
pub fn choose_source() -> Result<Option<std::path::PathBuf>, String> {
    Err("The open dialog requires Windows".into())
}
#[cfg(not(windows))]
pub fn choose_output(_: &str) -> Result<Option<std::path::PathBuf>, String> {
    Err("The save dialog requires Windows".into())
}
#[cfg(not(windows))]
pub fn choose_color(_: u32) -> Result<Option<u32>, String> {
    Err("The color picker requires Windows".into())
}
#[cfg(target_os = "linux")]
pub fn run_with_menus(
    title: &str,
    menus: Menus,
    update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    linux::run(title, !menus.is_empty(), update).map_err(|e| format!("{title}: {e}"))
}
#[cfg(not(any(windows, target_os = "linux")))]
pub fn run_with_menus(
    _: &str,
    _: Menus,
    _: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    Err("The graphical preview requires Windows".into())
}
#[cfg(any(windows, target_os = "linux"))]
pub mod gpu;

pub fn run(title: &str, update: impl FnMut(&[Input], u64) -> Frame) -> Result<(), String> {
    run_with_menus(title, &[], update)
}
