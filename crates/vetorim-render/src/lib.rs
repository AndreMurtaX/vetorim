#[cfg(any(windows, target_os = "linux", target_os = "macos", test))]
struct FrameClock {
    last: std::time::Instant,
    suspended: bool,
}

#[cfg(any(windows, target_os = "linux", target_os = "macos", test))]
impl FrameClock {
    fn new(last: std::time::Instant) -> Self {
        Self {
            last,
            suspended: false,
        }
    }

    // Discard both boundaries. Even if a whole interruption fits between two
    // frames, the host can signal it without changing the user's pause state.
    fn tick(&mut self, now: std::time::Instant, suspended: bool, interrupted: bool) -> u64 {
        let was_suspended = std::mem::replace(&mut self.suspended, suspended);
        if suspended || was_suspended || interrupted {
            self.last = now;
            return 0;
        }
        let ms = (now - self.last).as_millis() as u64;
        self.last += std::time::Duration::from_millis(ms);
        ms
    }
}

#[test]
fn desktop_clock_preserves_visible_time_only() {
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let mut clock = FrameClock::new(start);
    let mut step = |us, hidden, interrupted| {
        clock.tick(start + Duration::from_micros(us), hidden, interrupted)
    };
    assert_eq!(step(16500, false, false), 16);
    assert_eq!(step(33000, false, false), 17);
    assert_eq!(step(50000, true, false), 0);
    assert_eq!(step(10_000_000, true, false), 0);
    assert_eq!(step(20_000_000, false, false), 0);
    assert_eq!(step(20_016_000, false, false), 16);
    assert_eq!(step(30_000_000, false, true), 0);
    assert_eq!(step(30_020_000, false, false), 20);
}

#[cfg(any(windows, test))]
pub mod audio;
pub mod bitmap;
#[cfg(any(windows, test))]
mod software;
pub mod svg;
pub mod three_d;
use vetorim_core::Point;
pub use vetorim_vector::Figure;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Down(Point),
    ShiftDown(Point),
    Target(Point),
    TargetDrag(Point),
    Drag(Point),
    Up,
    New,
    Open,
    #[cfg(windows)]
    SaveComponent,
    #[cfg(windows)]
    InsertComponent,
    #[cfg(windows)]
    ImportSvg,
    #[cfg(windows)]
    ImportBmp,
    #[cfg(windows)]
    AddText,
    #[cfg(windows)]
    EditText,
    InsertPanel,
    BindPanel,
    #[cfg(windows)]
    OpenProject,
    #[cfg(windows)]
    NewTemplate(&'static str),
    #[cfg(windows)]
    AttachController,
    #[cfg(windows)]
    DetachController,
    Capture,
    AllTargets,
    Undo,
    Redo,
    Key(u32),
    Arrow(vetorim_core::Arrow),
    Resize(vetorim_core::Arrow),
    AlignStage(vetorim_core::Arrow),
    ShiftKey(u32),
    SeekTenth(u8),
    SeekPermille(u16),
    InspectDestination(usize),
    InspectLabel {
        previous: bool,
    },
    SelectLayer(usize),
    TimeMarker {
        index: usize,
        position: Option<u16>,
    },
}
pub type Menus = &'static [(&'static str, &'static [(&'static str, Input)])];
/// Positions are thousandths of the preview range. Each marker keeps its source index.
#[derive(Default)]
pub struct PreviewTimeline {
    pub position: u16,
    pub destinations: Vec<(usize, u16)>,
}

/// Editable local coordinates and Studio actions, independent of the scene format.
#[derive(Clone, PartialEq, Eq)]
pub struct Properties {
    pub index: usize,
    pub id: String,
    pub parent: Option<String>,
    pub shape: &'static str,
    pub color: u32,
    pub position: Point,
    pub size: Point,
    /// X, Y, width and height pairs, followed by fill and rename.
    pub actions: [Input; 10],
}

mod keyframes;
pub use keyframes::Keyframes;

pub const LAYER_ROWS: usize = 6;
#[derive(Clone, PartialEq, Eq)]
pub struct LayerRow {
    pub index: usize,
    pub id: String,
    pub depth: usize,
    pub selected: bool,
}
#[derive(Clone, PartialEq, Eq, Default)]
pub struct LayerPage {
    pub rows: Vec<LayerRow>,
    pub page: usize,
    pub count: usize,
    pub previous: Option<usize>,
    pub next: Option<usize>,
}

/// Studio supplies labels and actions. The renderer owns screen geometry.
#[derive(Clone, PartialEq, Eq)]
pub struct CommandBar {
    pub properties: Option<Properties>,
    pub layers: Option<LayerPage>,
    pub keyframes: Option<Keyframes>,
    pub hint: &'static str,
    pub mode: &'static str,
    pub buttons: [(&'static str, Input); 8],
}

pub struct Frame {
    pub dirty: bool,
    pub active_point: Option<Point>,
    pub path: Option<Vec<Point>>,
    pub background: u32,
    pub figures: Vec<Figure>,
    pub selected: Option<usize>,
    pub status: String,
}
#[cfg(any(windows, target_os = "linux", target_os = "macos", test))]
fn guide_dots(a: Point, b: Point, mut paint: impl FnMut(i64, i64)) {
    use vetorim_core::{HEIGHT, WIDTH};
    let (x, y) = (i64::from(a.x), i64::from(a.y));
    let (dx, dy) = (i64::from(b.x) - x, i64::from(b.y) - y);
    let (start, d, limit) = if dx.abs() >= dy.abs() {
        (x, dx, WIDTH)
    } else {
        (y, dy, HEIGHT)
    };
    if d == 0 {
        return;
    }
    // Only iterate visible steps on the dominant axis, including the dot radius.
    let (lo, hi) = if d > 0 {
        (-2 - start, i64::from(limit) + 1 - start)
    } else {
        (start - i64::from(limit) - 1, start + 2)
    };
    let first = (lo.max(10) + 9) / 10;
    let last = hi.min(d.abs() - 1) / 10;
    for n in first..=last {
        let offset =
            |delta: i64| (i128::from(delta) * i128::from(n * 10) / i128::from(d.abs())) as i64;
        paint(x + offset(dx), y + offset(dy));
    }
}
#[cfg(windows)]
mod desktop;
#[cfg(any(target_os = "linux", target_os = "macos", test))]
mod desktop_input;
#[cfg(any(target_os = "linux", target_os = "macos", test))]
mod guides;
#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(any(target_os = "macos", test))]
mod macos;
#[cfg(windows)]
mod rename;
#[cfg(windows)]
mod script_editor;
#[cfg(all(windows, feature = "menu-test"))]
pub use desktop::{
    SliderFocus, WorkspaceStep, dispatch_file_item, exercise_capture_loss, exercise_focus_click,
    exercise_focus_cycle, exercise_focus_resume, exercise_interrupted_click, exercise_slider_batch,
    exercise_slider_focus, exercise_slider_late_release, exercise_slider_retransfer,
    exercise_slider_tracks, exercise_slider_transfer, exercise_workspace,
};
#[cfg(windows)]
pub use desktop::{
    choose_bmp, choose_color, choose_component, choose_controller, choose_layer_id,
    choose_lettering, choose_output, choose_source, choose_svg, edit_script, edit_script_at,
    edit_script_checked, run_with_destinations, run_with_menus, run_with_timeline,
    run_with_workspace, stage_has_capture,
};
#[cfg(all(windows, feature = "menu-test"))]
pub use script_editor::exercise_draft;
#[cfg(not(windows))]
pub fn run_with_workspace(
    title: &str,
    menus: Menus,
    mut update: impl FnMut(&[Input], u64) -> (Frame, Option<PreviewTimeline>, CommandBar),
) -> Result<(), String> {
    run_with_menus(title, menus, |inputs, ms| update(inputs, ms).0)
}
#[cfg(not(windows))]
pub fn run_with_destinations(
    title: &str,
    menus: Menus,
    mut update: impl FnMut(&[Input], u64) -> (Frame, Option<PreviewTimeline>),
) -> Result<(), String> {
    run_with_menus(title, menus, |inputs, ms| update(inputs, ms).0)
}

#[cfg(not(windows))]
pub fn run_with_timeline(
    title: &str,
    menus: Menus,
    mut update: impl FnMut(&[Input], u64) -> (Frame, Option<u16>),
) -> Result<(), String> {
    run_with_menus(title, menus, |inputs, ms| update(inputs, ms).0)
}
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
#[cfg(target_os = "macos")]
pub fn run_with_menus(
    title: &str,
    menus: Menus,
    update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    macos::host::run(
        title,
        macos::WindowMode::standard(!menus.is_empty()),
        false,
        update,
    )
}

/// Exercise AppKit on the application main thread without exposing a window.
#[cfg(target_os = "macos")]
pub fn check_appkit(
    studio: bool,
    update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    macos::host::run(
        "Vetorim window check",
        macos::WindowMode::standard(studio),
        true,
        update,
    )
}
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn run_with_menus(
    _: &str,
    _: Menus,
    _: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    Err("Graphical preview is unavailable on this host. Use Studio --edit or Player --replay and --svg.".into())
}
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
pub mod gpu;

pub fn run(title: &str, update: impl FnMut(&[Input], u64) -> Frame) -> Result<(), String> {
    run_with_menus(title, &[], update)
}

/// Run a menu-free Studio preview with its own history shortcuts on AppKit.
pub fn run_3d_preview(
    title: &str,
    update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        macos::host::run(title, macos::WindowMode::Preview3D, false, update)
    }
    #[cfg(not(target_os = "macos"))]
    run(title, update)
}
