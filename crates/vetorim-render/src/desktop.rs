//! Windows stage presentation and editor overlays. The window thread owns all handles.
use super::gpu::Offscreen;
use super::*;
use std::{
    ptr::null_mut,
    time::{Duration, Instant},
};
use vetorim_core::{HEIGHT, Shape, WIDTH};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::Dialogs::{
                CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW, ChooseColorW, CommDlgExtendedError,
                GetOpenFileNameW, GetSaveFileNameW, OFN_DONTADDTORECENT, OFN_EXPLORER,
                OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OFN_NOTESTFILECREATE,
                OFN_PATHMUSTEXIST, OPENFILENAMEW,
            },
            Input::KeyboardAndMouse::{
                GetActiveWindow, GetCapture, GetKeyState, ReleaseCapture, SetCapture, VK_CONTROL,
                VK_LMENU, VK_LWIN, VK_MENU, VK_RMENU, VK_RWIN, VK_SHIFT,
            },
            WindowsAndMessaging::*,
        },
    },
    core::w,
};
// WM_CLOSE can also arrive synchronously through WM_SYSCOMMAND.
thread_local! {static CLOSING:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};}
// DispatchMessageW can enter a modal loop between frame samples.
thread_local! {static RESET_CLOCK:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};}
fn elapsed_ms(clock: &mut FrameClock, now: Instant, iconic: bool) -> u64 {
    clock.tick(now, iconic, RESET_CLOCK.replace(false))
}
// Snapshot for clients that must finish a gesture even if WM_LBUTTONUP
// was delivered to another window. No extra events for existing clients.
thread_local! {static STAGE_CAPTURE:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};}
/// True while the current Windows frame callback's window owns mouse capture.
pub fn stage_has_capture() -> bool {
    STAGE_CAPTURE.get()
}
const BAR: i32 = 42;
mod toolbar;
const MENU_EVENT: u32 = WM_APP + 1;

fn command(menus: Menus, id: usize) -> Option<Input> {
    let index = id.checked_sub(1)?;
    menus
        .iter()
        .flat_map(|(_, items)| items.iter())
        .nth(index)
        .map(|(_, input)| *input)
}

fn attach_menus(hwnd: HWND, menus: Menus) -> Result<(), String> {
    if menus.is_empty() {
        return Ok(());
    }
    // SAFETY: The caller owns the window on this thread. AppendMenuW copies each
    // label. Attached popups belong to root, which belongs to hwnd after SetMenu.
    unsafe {
        let root = CreateMenu();
        if root.is_null() {
            return Err("Cannot create menu bar".into());
        }
        let mut id = 0usize;
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
        for (title, items) in menus {
            let popup = CreatePopupMenu();
            if popup.is_null()
                || AppendMenuW(root, MF_POPUP, popup as usize, wide(title).as_ptr()) == 0
            {
                if !popup.is_null() {
                    DestroyMenu(popup);
                }
                DestroyMenu(root);
                return Err("Cannot create menu group".into());
            }
            for (label, _) in *items {
                id += 1;
                if id > u16::MAX as usize
                    || AppendMenuW(popup, MF_STRING, id, wide(label).as_ptr()) == 0
                {
                    DestroyMenu(root);
                    return Err("Cannot create menu item".into());
                }
            }
        }
        if SetMenu(hwnd, root) == 0 {
            DestroyMenu(root);
            return Err("Cannot attach menu bar".into());
        }
    }
    Ok(())
}
fn color(rgb: u32) -> u32 {
    rgb.swap_bytes() >> 8
}
fn file_filter(extension: &str) -> Vec<u16> {
    format!("Vetorim (*.{extension})\0*.{extension}\0\0")
        .encode_utf16()
        .collect()
}
fn file_with(
    open: bool,
    extension: &str,
    show: impl FnOnce(&mut OPENFILENAMEW) -> Result<bool, String>,
) -> Result<Option<std::path::PathBuf>, String> {
    use std::os::windows::ffi::OsStringExt;
    let filter = file_filter(extension);
    let mut buffer = vec![0u16; 32768];
    let mut params = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: filter.as_ptr(),
        nFilterIndex: 1,
        lpstrTitle: if open && extension == "svg" {
            w!("Import SVG layers")
        } else if open && extension == "bmp" {
            w!("Import BMP image")
        } else if open && extension == "vcomp" {
            w!("Insert Vetorim component")
        } else if open && extension == "vts" {
            w!("Attach Vetorim controller")
        } else if open {
            w!("Open Vetorim source")
        } else {
            w!("Choose a new file name")
        },
        lpstrFile: buffer.as_mut_ptr(),
        nMaxFile: buffer.len() as u32,
        Flags: OFN_EXPLORER
            | OFN_NOCHANGEDIR
            | OFN_NOTESTFILECREATE
            | OFN_DONTADDTORECENT
            | OFN_PATHMUSTEXIST
            | if open {
                OFN_FILEMUSTEXIST | OFN_HIDEREADONLY
            } else {
                0
            },
        ..Default::default()
    };
    // The Windows open dialog can change the process directory even on cancel.
    let original = std::env::current_dir().map_err(|e| e.to_string())?;
    let result = show(&mut params);
    if std::env::current_dir().as_ref().ok() != Some(&original) {
        std::env::set_current_dir(&original)
            .map_err(|e| format!("Cannot restore working directory: {e}"))?;
        if std::env::current_dir().as_ref().ok() != Some(&original) {
            return Err("Working directory changed during file selection".into());
        }
    }
    if !result? {
        return Ok(None);
    }
    let end = buffer
        .iter()
        .position(|&u| u == 0)
        .ok_or("Missing path terminator")?;
    let path = std::path::PathBuf::from(std::ffi::OsString::from_wide(&buffer[..end]));
    if !path.is_absolute() {
        return Err("Expected an absolute file path".into());
    }
    Ok(Some(path))
}

pub fn choose_output(extension: &str) -> Result<Option<std::path::PathBuf>, String> {
    choose_file(extension, false)
}
pub fn choose_layer_id(initial: &str) -> Result<Option<String>, String> {
    // SAFETY: Both handles are queried on the UI thread.
    let owner = unsafe {
        if !GetCapture().is_null() {
            return Err("Release the mouse before renaming a layer".into());
        }
        GetActiveWindow()
    };
    let answer = super::rename::choose(owner, initial);
    RESET_CLOCK.set(true);
    answer
}
pub fn choose_lettering(initial: &str) -> Result<Option<String>, String> {
    // SAFETY: Both handles are queried on the UI thread.
    let owner = unsafe {
        if !GetCapture().is_null() {
            return Err("Release the mouse before editing text".into());
        }
        GetActiveWindow()
    };
    let answer = super::rename::lettering(owner, initial);
    RESET_CLOCK.set(true);
    answer
}
pub fn edit_script(initial: &str, message: &str, line: usize) -> Result<Option<String>, String> {
    edit_script_at(initial, message, (line, 1))
}

/// Open at a one-based line and Unicode scalar column.
pub fn edit_script_at(
    initial: &str,
    message: &str,
    position: (usize, usize),
) -> Result<Option<String>, String> {
    edit_script_checked(initial, message, position, None)
}

pub fn edit_script_checked(
    initial: &str,
    message: &str,
    position: (usize, usize),
    check: Option<super::script_editor::ScriptCheck>,
) -> Result<Option<String>, String> {
    #[cfg(feature = "menu-test")]
    if super::script_editor::probing() {
        return super::script_editor::show_checked(null_mut(), initial, message, position, check);
    }
    // SAFETY: Both handles are queried on the UI thread.
    let owner = unsafe {
        if !GetCapture().is_null() {
            return Err("Release the mouse before editing a controller".into());
        }
        GetActiveWindow()
    };
    if owner.is_null() {
        return Err("Activate Studio before editing a controller".into());
    }
    let result = super::script_editor::show_checked(owner, initial, message, position, check);
    RESET_CLOCK.set(true);
    result
}

pub fn choose_controller() -> Result<Option<std::path::PathBuf>, String> {
    choose_file("vts", true)
}

#[test]
fn controller_filter() {
    file_with(true, "vts", |params| {
        let expected: Vec<_> = "Vetorim (*.vts)\0*.vts\0\0".encode_utf16().collect();
        assert_eq!(file_filter("vts"), expected);
        assert_ne!(params.Flags & OFN_FILEMUSTEXIST, 0);
        Ok(false)
    })
    .unwrap();
}
pub fn choose_component() -> Result<Option<std::path::PathBuf>, String> {
    choose_file("vcomp", true)
}
pub fn choose_bmp() -> Result<Option<std::path::PathBuf>, String> {
    choose_file("bmp", true)
}
pub fn choose_svg() -> Result<Option<std::path::PathBuf>, String> {
    choose_file("svg", true)
}
pub fn choose_source() -> Result<Option<std::path::PathBuf>, String> {
    choose_file("json", true)
}
fn choose_file(extension: &str, open: bool) -> Result<Option<std::path::PathBuf>, String> {
    file_with(open, extension, |params| {
        // SAFETY: The UI thread owns the active window. The filter and output
        // buffer remain live for the synchronous call, with capacity in WCHARs.
        unsafe {
            params.hwndOwner = GetActiveWindow();
            if params.hwndOwner.is_null() || !GetCapture().is_null() {
                return Err("Activate Studio and release the mouse before choosing a file".into());
            }
            let accepted = if open {
                GetOpenFileNameW(params)
            } else {
                GetSaveFileNameW(params)
            } != 0;
            let error = if accepted { 0 } else { CommDlgExtendedError() };
            RESET_CLOCK.set(true);
            if error != 0 {
                return Err(format!("File dialog failed ({error})"));
            }
            Ok(accepted)
        }
    })
}

#[test]
fn dialog_directory() {
    // Change the process directory only in an isolated test executable.
    const CHILD: &str = "VETORIM_DIRECTORY_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "desktop::dialog_directory", "--nocapture"])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        return;
    }
    let cwd = std::env::current_dir().unwrap();
    let other = cwd.parent().unwrap();
    for open in [true, false] {
        for outcome in [Ok(true), Ok(false), Err("failure".to_string())] {
            let path = cwd.join("scene.json");
            let result = file_with(open, "json", |params| {
                std::env::set_current_dir(other).unwrap();
                use std::os::windows::ffi::OsStrExt;
                let units: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
                assert!(units.len() < params.nMaxFile as usize);
                // SAFETY: The dialog supplies a writable buffer of nMaxFile units.
                unsafe {
                    std::ptr::copy_nonoverlapping(units.as_ptr(), params.lpstrFile, units.len())
                };
                outcome.clone()
            });
            assert_eq!(std::env::current_dir().unwrap(), cwd);
            assert_eq!(result, outcome.map(|ok| ok.then_some(path)));
        }
    }
}
#[test]
fn reverse_shortcut() {
    assert_eq!(key_input(81, false, false, false), Some(Input::Key(81)));
    assert_eq!(key_input(81, false, true, false), Some(Input::ShiftKey(81)));
    assert_eq!(key_input(81, true, false, false), None);
}
#[test]
fn capture_shortcut() {
    assert_eq!(key_input(66, true, false, false), Some(Input::Capture));
    assert_eq!(key_input(66, false, false, false), Some(Input::Key(66)));
    assert_eq!(key_input(66, true, false, true), None);
    assert_eq!(key_input(66, true, true, false), None);
}
#[test]
fn new_shortcut() {
    assert_eq!(key_input(78, true, false, false), Some(Input::New));
    assert_eq!(key_input(78, true, true, false), None);
    assert_eq!(key_input(78, true, false, true), None);
    assert_eq!(key_input(78, false, false, false), Some(Input::Key(78)));
}
#[test]
fn open_dialog() {
    assert!(
        file_with(true, "json", |p| {
            assert_ne!(p.Flags & OFN_NOCHANGEDIR, 0);
            assert_ne!(p.Flags & OFN_FILEMUSTEXIST, 0);
            Ok(false)
        })
        .unwrap()
        .is_none()
    );
    assert_eq!(key_input(79, true, false, false), Some(Input::Open));
    assert_eq!(key_input(79, true, true, false), None);
    assert_eq!(key_input(79, true, false, true), None);
    assert_eq!(key_input(79, false, false, false), Some(Input::Key(79)));
}
#[test]
fn output_dialog() {
    let path = r"C:\Art work\Moon ðŸŒ™";
    let result = file_with(false, "json", |p| {
        assert_ne!(p.Flags & OFN_NOCHANGEDIR, 0);
        assert_ne!(p.Flags & OFN_NOTESTFILECREATE, 0);
        let units: Vec<_> = path.encode_utf16().chain([0]).collect();
        assert!(units.len() < p.nMaxFile as usize);
        // SAFETY: file_with supplies a separate writable buffer of nMaxFile units.
        unsafe { std::ptr::copy_nonoverlapping(units.as_ptr(), p.lpstrFile, units.len()) };
        Ok(true)
    })
    .unwrap()
    .unwrap();
    assert_eq!(result, std::path::Path::new(path));
    assert!(file_with(false, "json", |_| Ok(false)).unwrap().is_none());
    assert!(file_with(false, "vplay", |_| Err("failed".into())).is_err());
    assert!(file_with(false, "json", |_| Ok(true)).is_err());
}

fn pick_with(
    initial: u32,
    show: impl FnOnce(&mut CHOOSECOLORW) -> Result<bool, String>,
) -> Result<Option<u32>, String> {
    let mut custom = [0xffffff; 16];
    let mut params = CHOOSECOLORW {
        lStructSize: size_of::<CHOOSECOLORW>() as u32,
        Flags: CC_FULLOPEN | CC_RGBINIT,
        lpCustColors: custom.as_mut_ptr(),
        rgbResult: color(initial),
        ..Default::default()
    };
    Ok(show(&mut params)?.then(|| color(params.rgbResult)))
}

/// Open the system picker on the editor thread. Colors are packed as 0xRRGGBB.
pub fn choose_color(initial: u32) -> Result<Option<u32>, String> {
    pick_with(initial, |params| {
        // SAFETY: The owner belongs to this thread. The synchronous dialog borrows
        // the structure and its 16 custom colors only for the duration of this call.
        unsafe {
            params.hwndOwner = GetActiveWindow();
            if params.hwndOwner.is_null() || !GetCapture().is_null() {
                return Err("Activate Studio and release the mouse before choosing a color".into());
            }
            let accepted = ChooseColorW(params) != 0;
            let error = if accepted { 0 } else { CommDlgExtendedError() };
            RESET_CLOCK.set(true);
            if error != 0 {
                return Err(format!("Color dialog failed ({error})"));
            }
            Ok(accepted)
        }
    })
}

#[test]
fn dialog_channels() {
    let result = pick_with(0x1122aa, |p| {
        assert_eq!(p.rgbResult, 0xaa2211);
        assert_eq!(p.Flags, CC_FULLOPEN | CC_RGBINIT);
        assert!(!p.lpCustColors.is_null());
        p.rgbResult = 0x12cb35;
        Ok(true)
    })
    .unwrap();
    assert_eq!(result, Some(0x35cb12));
    assert_eq!(pick_with(0, |_| Ok(false)).unwrap(), None);
    assert!(pick_with(0, |_| Err("test".into())).is_err());
}
#[cfg(feature = "menu-test")]
thread_local! {static FOCUS_MESSAGE:std::cell::Cell<u32>=const {std::cell::Cell::new(0)};}

#[cfg(feature = "menu-test")]
thread_local! {
    static FOCUS_TRACE: std::cell::Cell<Option<Vec<u32>>> = const { std::cell::Cell::new(None) };
}

unsafe extern "system" fn window(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        #[cfg(feature = "menu-test")]
        if matches!(msg, WM_KILLFOCUS | WM_SETFOCUS) {
            FOCUS_MESSAGE.set(msg);
        }
        #[cfg(feature = "menu-test")]
        if (matches!(msg, WM_LBUTTONDOWN | WM_KILLFOCUS | WM_SETFOCUS)
            || (msg == WM_MOUSEMOVE && w & 1 != 0))
            && let Some(mut trace) = FOCUS_TRACE.take()
        {
            trace.push(msg);
            FOCUS_TRACE.set(Some(trace));
        }
        // Focus can change synchronously between two queued mouse messages.
        // Stop forwarding held moves without releasing another window's capture.
        if msg == WM_KILLFOCUS && GetCapture() == hwnd {
            ReleaseCapture();
        }
        // Native menu selection can arrive synchronously inside DispatchMessageW.
        if msg == WM_COMMAND && l == 0 && w <= u16::MAX as usize {
            PostMessageW(hwnd, MENU_EVENT, w, 0);
            return 0;
        }
        if matches!(msg, WM_EXITMENULOOP | WM_EXITSIZEMOVE)
            || (msg == WM_SIZE && w == SIZE_MINIMIZED as usize)
        {
            RESET_CLOCK.set(true);
        }
        if msg == WM_CLOSE {
            CLOSING.set(true);
            return 0;
        }
        if msg == WM_DESTROY {
            PostQuitMessage(0);
            return 0;
        }
        DefWindowProcW(hwnd, msg, w, l)
    }
}
// SAFETY: dc must have a selected bitmap large enough for the stage.
unsafe fn transfer(dc: HDC, pixels: &[u8]) -> bool {
    if pixels.len() != (WIDTH * HEIGHT * 4) as usize {
        return false;
    }
    // BGRA8, one DWORD-aligned row per scanline. Negative height preserves top-down order.
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: WIDTH,
            biHeight: -HEIGHT,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        SetDIBitsToDevice(
            dc,
            0,
            0,
            WIDTH as u32,
            HEIGHT as u32,
            0,
            0,
            0,
            HEIGHT as u32,
            pixels.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
        ) == HEIGHT
    }
}

// SAFETY: dc is a valid memory context with a selected bitmap.
#[cfg(test)]
unsafe fn paint(dc: HDC, f: &Frame, renderer: &mut Option<Offscreen>) {
    unsafe { paint_frame(dc, f, renderer, None) }
}

const RAIL_LEFT: i32 = 14;
const RAIL_SPAN: i32 = WIDTH - 2 * RAIL_LEFT;
const RAIL_TOP: i32 = HEIGHT + 24;

fn rail_x(value: u16) -> i32 {
    RAIL_LEFT + (i32::from(value.min(1000)) * RAIL_SPAN + 500) / 1000
}

fn marker_x(value: u16) -> i32 {
    rail_x(value).clamp(RAIL_LEFT + 5, WIDTH - RAIL_LEFT - 5)
}

#[derive(Clone)]
struct MarkerDrag {
    track: Keyframes,
    index: usize,
    start: i32,
    x: i32,
}
impl MarkerDrag {
    fn position(&self) -> Option<u16> {
        if self.x.abs_diff(self.start) < 3 {
            return None;
        }
        let Input::SeekPermille(value) = scrub(self.x, None) else {
            unreachable!()
        };
        Some(value)
    }
}

fn design_rail(track: &Keyframes) -> PreviewTimeline {
    let total = track
        .weights
        .iter()
        .map(|&x| u32::from(x))
        .sum::<u32>()
        .max(1);
    let mut prefix = 0;
    let mut rail = PreviewTimeline::default();
    for (index, &weight) in track
        .weights
        .iter()
        .take(track.weights.len().saturating_sub(1))
        .enumerate()
    {
        prefix += u32::from(weight);
        let value = ((1000 * prefix + total / 2) / total) as u16;
        rail.destinations.push((index, value));
        if index == track.active {
            rail.position = value;
        }
    }
    rail
}

fn scrub(x: i32, rail: Option<&PreviewTimeline>) -> Input {
    if let Some((_, index)) = rail
        .into_iter()
        .flat_map(|rail| &rail.destinations)
        .map(|&(index, value)| (x.abs_diff(marker_x(value)), index))
        .filter(|&(distance, _)| distance <= 4)
        .min()
    {
        return Input::InspectDestination(index);
    }
    let distance = x.clamp(RAIL_LEFT, WIDTH - RAIL_LEFT) - RAIL_LEFT;
    Input::SeekPermille(((distance * 1000 + RAIL_SPAN / 2) / RAIL_SPAN) as u16)
}

unsafe fn paint_frame(
    dc: HDC,
    f: &Frame,
    renderer: &mut Option<Offscreen>,
    timeline: Option<&PreviewTimeline>,
) {
    unsafe {
        let brush = GetStockObject(DC_BRUSH);
        let old = SelectObject(dc, brush);
        let pen = SelectObject(dc, GetStockObject(NULL_PEN));
        if let Some(gpu) = renderer.as_mut() {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                gpu.stage(f.background, &f.figures)
                    .map(|pixels| transfer(dc, pixels))
            }));
            let failure = match result {
                Ok(Ok(true)) => None,
                Ok(Ok(false)) => Some("pixel transfer failed".to_string()),
                Ok(Err(e)) => Some(e),
                Err(_) => Some("renderer panicked".to_string()),
            };
            if let Some(error) = failure {
                eprintln!("Vetorim: switching to GDI ({error})");
                *renderer = None;
            }
        }
        let composited = renderer.is_none()
            && f.figures.iter().any(|fig| {
                matches!(fig.shape, Shape::Text(_))
                    || fig.alpha != 255
                    || fig.transform.is_some()
                    || fig.gradient.is_some()
            })
            && crate::software::composite(f.background, &f.figures)
                .is_ok_and(|pixels| transfer(dc, &pixels));
        if renderer.is_none() && !composited {
            SetDCBrushColor(dc, color(f.background));
            // FillRect covers the final row and column even with a null pen.
            FillRect(
                dc,
                &RECT {
                    left: 0,
                    top: 0,
                    right: WIDTH,
                    bottom: HEIGHT,
                },
                brush,
            );
            for fig in &f.figures {
                let p = fig.pos;
                let q = p.offset(fig.size);
                SetDCBrushColor(dc, color(fig.rgb));
                match fig.shape {
                    Shape::Group => continue,
                    Shape::Text(ref label) => {
                        let x = |v: f64| p.x + (v * f64::from(fig.size.x)).round() as i32;
                        let y = |v: f64| p.y + (v * f64::from(fig.size.y)).round() as i32;
                        for [l, t, r, b] in label.spans() {
                            Rectangle(dc, x(l), y(t), x(r), y(b));
                        }
                    }
                    Shape::Ellipse => {
                        Ellipse(dc, p.x, p.y, q.x, q.y);
                    }
                    Shape::Rect => {
                        Rectangle(dc, p.x, p.y, q.x, q.y);
                    }
                    Shape::Diamond | Shape::Star | Shape::Path(_) => {
                        let pts: Vec<_> = fig
                            .shape
                            .contour()
                            .iter()
                            .map(|&(x, y)| POINT {
                                x: p.x + (x * f64::from(fig.size.x)).round() as i32,
                                y: p.y + (y * f64::from(fig.size.y)).round() as i32,
                            })
                            .collect();
                        Polygon(dc, pts.as_ptr(), pts.len() as i32);
                    }
                    Shape::Triangle => {
                        let pts = fig.triangle().map(|v| POINT { x: v.x, y: v.y });
                        Polygon(dc, pts.as_ptr(), 3);
                    }
                }
            }
        }
        if let Some(s) = f.selected.and_then(|i| f.figures.get(i)) {
            let (p, q) = s.selection_box();
            DrawFocusRect(
                dc,
                &RECT {
                    left: p.x - 3,
                    top: p.y - 3,
                    right: q.x + 3,
                    bottom: q.y + 3,
                },
            );
        }
        if let Some(path) = &f.path {
            let previous = SelectObject(dc, GetStockObject(DC_PEN));
            SetDCPenColor(dc, color(0x122039));
            SetDCBrushColor(dc, color(0x50ffdb));
            for pair in path.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                super::guide_dots(a, b, |x, y| {
                    if (-2..=902).contains(&x) && (-2..=542).contains(&y) {
                        let (x, y) = (x as i32, y as i32);
                        Ellipse(dc, x - 2, y - 2, x + 3, y + 3);
                    }
                });
                Ellipse(dc, b.x - 7, b.y - 7, b.x + 8, b.y + 8);
            }
            if let Some(p) = f.active_point {
                SetDCBrushColor(dc, color(0xffcf43));
                Ellipse(dc, p.x - 9, p.y - 9, p.x + 10, p.y + 10);
            }
            SelectObject(dc, previous);
        }
        SetDCBrushColor(dc, color(0x101624));
        FillRect(
            dc,
            &RECT {
                left: 0,
                top: HEIGHT,
                right: WIDTH,
                bottom: HEIGHT + BAR,
            },
            brush,
        );
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, color(0xc8f7ea));
        let text: Vec<u16> = f.status.encode_utf16().collect();
        let y = if timeline.is_some() {
            HEIGHT + 3
        } else {
            HEIGHT + 11
        };
        TextOutW(dc, 14, y, text.as_ptr(), text.len() as i32);
        if let Some(rail) = timeline {
            let x = rail_x(rail.position);
            let y = RAIL_TOP + 8;
            SetDCBrushColor(dc, color(0x526681));
            Rectangle(dc, RAIL_LEFT, y - 2, WIDTH - RAIL_LEFT + 1, y + 3);
            SetDCBrushColor(dc, color(0x50ffdb));
            Rectangle(dc, RAIL_LEFT, y - 2, x + 1, y + 3);
            for i in 0..=10 {
                let tick = RAIL_LEFT + (i * RAIL_SPAN + 5) / 10;
                SetDCBrushColor(dc, color(if tick <= x { 0x50ffdb } else { 0x8194af }));
                Rectangle(dc, tick, y - 4, tick + 2, y + 5);
            }
            for &(_, value) in &rail.destinations {
                let center = marker_x(value);
                SetDCBrushColor(dc, color(0xe7adff));
                let diamond = [
                    POINT {
                        x: center,
                        y: y - 6,
                    },
                    POINT { x: center + 5, y },
                    POINT {
                        x: center,
                        y: y + 6,
                    },
                    POINT { x: center - 5, y },
                ];
                Polygon(dc, diamond.as_ptr(), 4);
                // Keep the tip visible when the playhead is on this destination.
                Rectangle(dc, center - 2, y - 8, center + 3, y - 5);
            }
            SetDCBrushColor(dc, color(0xffcf43));
            Ellipse(dc, x - 6, y - 6, x + 7, y + 7);
        }
        SelectObject(dc, pen);
        SelectObject(dc, old);
    }
}
pub fn run_with_menus(
    title: &str,
    menus: Menus,
    mut update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    run_with_timeline(title, menus, |inputs, ms| (update(inputs, ms), None))
}

/// The optional preview position is measured in thousandths of a cycle.
pub fn run_with_timeline(
    title: &str,
    menus: Menus,
    mut update: impl FnMut(&[Input], u64) -> (Frame, Option<u16>),
) -> Result<(), String> {
    run_with_destinations(title, menus, |inputs, ms| {
        let (frame, pos) = update(inputs, ms);
        (
            frame,
            pos.map(|position| PreviewTimeline {
                position,
                ..Default::default()
            }),
        )
    })
}

pub fn run_with_destinations(
    title: &str,
    menus: Menus,
    update: impl FnMut(&[Input], u64) -> (Frame, Option<PreviewTimeline>),
) -> Result<(), String> {
    timeline_loop(
        title,
        menus,
        update,
        WindowMode::Visible,
        &mut default_renderer(),
    )
}

pub fn run_with_workspace(
    title: &str,
    menus: Menus,
    mut update: impl FnMut(&[Input], u64) -> (Frame, Option<PreviewTimeline>, CommandBar),
) -> Result<(), String> {
    workspace_loop(
        title,
        menus,
        |inputs, ms| {
            let (frame, rail, bar) = update(inputs, ms);
            (frame, rail, Some(bar))
        },
        WindowMode::Visible,
        &mut default_renderer(),
        toolbar::SIZE,
    )
}

fn default_renderer() -> Option<Offscreen> {
    if std::env::var("VETORIM_RENDERER").as_deref() == Ok("gdi") {
        None
    } else {
        match std::panic::catch_unwind(Offscreen::new) {
            Ok(Ok(gpu)) if gpu.adapter.device_type != wgpu::DeviceType::Cpu => {
                eprintln!(
                    "Vetorim: {} via {:?}",
                    gpu.adapter.name, gpu.adapter.backend
                );
                Some(gpu)
            }
            Ok(Ok(_)) => {
                eprintln!("Vetorim: using GDI instead of a CPU adapter");
                None
            }
            Ok(Err(e)) => {
                eprintln!("Vetorim: using GDI ({e})");
                None
            }
            Err(_) => {
                eprintln!("Vetorim: graphics initialization failed, using GDI");
                None
            }
        }
    }
}
fn left_press(studio: bool, flags: usize, p: Point) -> Input {
    const MK_SHIFT: usize = 0x0004;
    if studio && flags & MK_SHIFT != 0 {
        Input::ShiftDown(p)
    } else {
        Input::Down(p)
    }
}
#[test]
fn studio_pointer_selection() {
    let p = Point { x: 42, y: 10 };
    assert_eq!(left_press(true, 5, p), Input::ShiftDown(p));
    assert_eq!(left_press(true, 1, p), Input::Down(p));
    assert_eq!(left_press(false, 5, p), Input::Down(p));
}
fn window_key_input(code: usize, repeated: bool, down: impl Fn(u16) -> bool) -> Option<Input> {
    // AltGr may also set Control. Do not turn system chords into editor commands.
    if [VK_MENU, VK_LMENU, VK_RMENU, VK_LWIN, VK_RWIN]
        .into_iter()
        .any(&down)
    {
        return None;
    }
    key_input(code, down(VK_CONTROL), down(VK_SHIFT), repeated)
}
#[test]
fn ignore_extra_modifiers() {
    for code in [13, 27, 32, 69, 70, 83] {
        for shift in [true, false] {
            assert_eq!(key_input(code, true, shift, false), None);
        }
    }
    for extra in [VK_MENU, VK_LMENU, VK_RMENU, VK_LWIN, VK_RWIN] {
        for code in [71, 84] {
            for modifier in [VK_CONTROL, VK_SHIFT] {
                assert_eq!(
                    window_key_input(code, false, |k| k == extra || k == modifier),
                    None,
                    "{code} {extra} {modifier}"
                );
            }
        }
    }
    assert_eq!(
        window_key_input(71, false, |k| k == VK_CONTROL),
        Some(Input::AllTargets)
    );
    assert_eq!(
        window_key_input(84, false, |k| k == VK_SHIFT),
        Some(Input::ShiftKey(84))
    );
}
#[test]
fn timeline_nudge_keys() {
    for key in [188, 190] {
        assert_eq!(
            key_input(key, false, false, false),
            Some(Input::Key(key as u32))
        );
        assert_eq!(
            key_input(key, false, true, false),
            Some(Input::ShiftKey(key as u32))
        );
        for shift in [false, true] {
            assert_eq!(key_input(key, true, shift, false), None);
            assert_eq!(key_input(key, false, shift, true), None);
        }
    }
}

fn key_input(code: usize, control: bool, shift: bool, repeated: bool) -> Option<Input> {
    use vetorim_core::Arrow::*;
    if repeated {
        return None;
    }
    if matches!(code, 113..=120 | 122) && (control || shift) {
        return None;
    }
    Some(match (control, code) {
        (true, 48..=57) if !shift => Input::SeekTenth((code - 48) as u8),
        (true, 48..=57) => return None,
        (true, 66) if !shift => Input::Capture,
        (true, 71) if !shift => Input::AllTargets,
        (true, 78) if !shift => Input::New,
        (true, 79) if !shift => Input::Open,
        (true, 65 | 66 | 78 | 79 | 82 | 188 | 190) => return None,
        (_, 219 | 221) if control || shift => return None,
        (true, 90) => Input::Undo,
        (true, 89) => Input::Redo,
        (true, 37..=40) if shift => Input::AlignStage([Left, Up, Right, Down][code - 37]),
        (true, 37..=40) => Input::Resize([Left, Up, Right, Down][code - 37]),
        (true, 8 | 13 | 27 | 32 | 33 | 34 | 67..=77 | 80 | 81 | 83..=88) => {
            return None;
        }
        (false, key @ (8 | 9 | 33 | 34 | 37..=40 | 52..=57 | 65..=90 | 188 | 190)) if shift => {
            Input::ShiftKey(key as u32)
        }
        (false, 37..=40) => Input::Arrow([Left, Up, Right, Down][code - 37]),
        _ => Input::Key(code as u32),
    })
}

#[test]
fn gradient_and_group_shortcuts() {
    for code in [72, 73, 79, 77, 85] {
        assert_eq!(
            key_input(code, false, true, false),
            Some(Input::ShiftKey(code as u32))
        );
        assert_eq!(key_input(code, true, true, false), None);
        assert_eq!(key_input(code, false, true, true), None);
    }
}

#[test]
fn hierarchy_shortcut() {
    assert_eq!(key_input(122, false, false, false), Some(Input::Key(122)));
    assert_eq!(key_input(117, false, false, false), Some(Input::Key(117)));
    assert_eq!(key_input(118, false, false, false), Some(Input::Key(118)));
    assert_eq!(key_input(119, false, false, false), Some(Input::Key(119)));
    assert_eq!(key_input(120, false, false, false), Some(Input::Key(120)));
    assert_eq!(key_input(114, false, false, false), Some(Input::Key(114)));
    assert_eq!(key_input(115, false, false, false), Some(Input::Key(115)));
    for (ctrl, shift, repeat) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        assert_eq!(key_input(122, ctrl, shift, repeat), None);
        assert_eq!(key_input(117, ctrl, shift, repeat), None);
        assert_eq!(key_input(118, ctrl, shift, repeat), None);
        assert_eq!(key_input(119, ctrl, shift, repeat), None);
        assert_eq!(key_input(120, ctrl, shift, repeat), None);
        assert_eq!(key_input(114, ctrl, shift, repeat), None);
        assert_eq!(key_input(115, ctrl, shift, repeat), None);
    }
    assert_eq!(key_input(88, false, true, false), Some(Input::ShiftKey(88)));
    assert_eq!(key_input(90, false, false, false), Some(Input::Key(90)));
    assert_eq!(key_input(90, false, true, false), Some(Input::ShiftKey(90)));
    assert_eq!(key_input(90, true, true, false), Some(Input::Undo));
    assert_eq!(key_input(82, false, false, false), Some(Input::Key(82)));
    assert_eq!(key_input(82, false, true, false), Some(Input::ShiftKey(82)));
    for shift in [false, true] {
        assert_eq!(key_input(82, true, shift, false), None);
    }
    assert_eq!(key_input(65, false, false, false), Some(Input::Key(65)));
    for shift in [false, true] {
        assert_eq!(key_input(65, true, shift, false), None);
        assert_eq!(key_input(65, true, shift, true), None);
    }
    assert_eq!(key_input(65, false, true, false), Some(Input::ShiftKey(65)));
    assert_eq!(key_input(70, false, true, false), Some(Input::ShiftKey(70)));
    assert_eq!(key_input(89, false, true, false), Some(Input::ShiftKey(89)));
    assert_eq!(key_input(89, false, true, true), None);
    assert_eq!(key_input(89, false, false, false), Some(Input::Key(89)));
    assert_eq!(key_input(89, true, false, false), Some(Input::Redo));
    assert_eq!(key_input(89, false, false, true), None);
    assert_eq!(key_input(116, false, false, false), Some(Input::Key(116)));
    assert_eq!(key_input(116, true, false, false), None);
    assert_eq!(key_input(116, false, true, false), None);
    assert_eq!(key_input(116, false, false, true), None);
    assert_eq!(key_input(113, false, false, false), Some(Input::Key(113)));
    assert_eq!(key_input(113, false, true, false), None);
    assert_eq!(key_input(113, true, false, false), None);
    assert_eq!(key_input(113, false, false, true), None);
    assert_eq!(key_input(71, true, false, false), Some(Input::AllTargets));
    assert_eq!(key_input(71, true, false, true), None);
    assert_eq!(key_input(84, true, false, false), None);
    for code in [8, 33, 34, 66, 67, 71, 74, 75, 76, 78, 80, 84, 86, 87] {
        assert_eq!(
            key_input(code, false, true, false),
            Some(Input::ShiftKey(code as u32))
        );
        assert_eq!(
            key_input(code, false, false, false),
            Some(Input::Key(code as u32))
        );
        assert_eq!(key_input(code, true, true, false), None);
        assert_eq!(key_input(code, false, true, true), None);
    }
    assert_eq!(key_input(78, true, false, false), Some(Input::New));
    assert_eq!(key_input(68, false, true, false), Some(Input::ShiftKey(68)));
    assert_eq!(key_input(68, true, true, false), None);
    assert_eq!(key_input(68, false, false, false), Some(Input::Key(68)));
}
#[test]
fn seek_shortcuts() {
    for code in 48..=57 {
        assert_eq!(
            key_input(code, true, false, false),
            Some(Input::SeekTenth((code - 48) as u8))
        );
        assert_eq!(key_input(code, true, true, false), None);
        assert_eq!(key_input(code, true, false, true), None);
        assert_eq!(
            key_input(code, false, false, false),
            Some(Input::Key(code as u32))
        );
    }
}

#[test]
fn polygon_shortcuts() {
    for code in [86, 88] {
        assert_eq!(
            key_input(code, false, false, false),
            Some(Input::Key(code as u32))
        );
        assert_eq!(key_input(code, false, false, true), None);
        for shift in [false, true] {
            assert_eq!(key_input(code, true, shift, false), None);
        }
    }
}

#[test]
fn arrow_shortcuts() {
    use vetorim_core::Arrow::*;
    for (i, key) in [Left, Up, Right, Down].into_iter().enumerate() {
        let code = 37 + i;
        assert_eq!(
            key_input(code, false, false, false),
            Some(Input::Arrow(key))
        );
        assert_eq!(key_input(code, false, false, true), None);
        assert_eq!(
            key_input(code, true, false, false),
            Some(Input::Resize(key))
        );
        assert_eq!(
            key_input(code, true, true, false),
            Some(Input::AlignStage(key))
        );
        assert_eq!(key_input(code, true, true, true), None);
        assert_eq!(
            key_input(code, false, true, false),
            Some(Input::ShiftKey(code as u32))
        );
    }
}

#[cfg(feature = "menu-test")]
#[derive(Clone, Copy)]
pub enum WorkspaceStep {
    LoseFocus,
    RestoreFocus,
    HeldMove(Point),
    Press(Point),
    Release(Point),
    Click(Point),
    Key {
        code: usize,
        ctrl: bool,
        shift: bool,
    },
    Edit(&'static str),
    Playback(&'static str),
}

/// Run on an isolated test thread. Only its input queue receives synthetic keys.
#[cfg(feature = "menu-test")]
pub fn exercise_workspace(
    menus: Menus,
    steps: Vec<Vec<WorkspaceStep>>,
    mut update: impl FnMut(&[Input]) -> (Frame, Option<PreviewTimeline>, CommandBar),
) -> Result<(), String> {
    workspace_loop(
        "Vetorim Studio - alignment test",
        menus,
        |inputs, _| {
            let (frame, rail, bar) = update(inputs);
            (frame, rail, Some(bar))
        },
        WindowMode::Exercise(steps.into_iter()),
        &mut None,
        toolbar::SIZE,
    )
}

#[cfg(feature = "menu-test")]
struct ThreadKeys([u8; 256]);

#[cfg(feature = "menu-test")]
impl Drop for ThreadKeys {
    fn drop(&mut self) {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetKeyboardState;
        // SAFETY: restore the current thread's original 256-key table.
        unsafe { assert_ne!(SetKeyboardState(self.0.as_ptr()), 0) }
    }
}

#[cfg(feature = "menu-test")]
fn test_modifiers(ctrl: bool, shift: bool) -> ThreadKeys {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyboardState, SetKeyboardState, VK_LCONTROL, VK_LSHIFT,
    };
    // SAFETY: both arrays cover all 256 virtual keys on the test thread.
    unsafe {
        let mut original = [0; 256];
        assert_ne!(GetKeyboardState(original.as_mut_ptr()), 0);
        let saved = ThreadKeys(original);
        let mut state = [0; 256];
        state[VK_CONTROL as usize] = u8::from(ctrl) << 7;
        state[VK_LCONTROL as usize] = state[VK_CONTROL as usize];
        state[VK_SHIFT as usize] = u8::from(shift) << 7;
        state[VK_LSHIFT as usize] = state[VK_SHIFT as usize];
        assert_ne!(SetKeyboardState(state.as_ptr()), 0);
        saved
    }
}

#[cfg(feature = "menu-test")]
struct QueuedKey {
    code: usize,
    repeated: bool,
    ctrl: bool,
    shift: bool,
}

#[cfg(feature = "menu-test")]
unsafe fn exercise_step(
    hwnd: HWND,
    step: WorkspaceStep,
    keys: &mut std::collections::VecDeque<QueuedKey>,
) {
    // SAFETY: the workspace loop owns this live window and its menus.
    unsafe {
        match step {
            WorkspaceStep::LoseFocus | WorkspaceStep::RestoreFocus => {
                let message = if matches!(step, WorkspaceStep::LoseFocus) {
                    WM_KILLFOCUS
                } else {
                    WM_SETFOCUS
                };
                assert_ne!(PostMessageW(hwnd, message, 0, 0), 0);
            }
            WorkspaceStep::HeldMove(p) => {
                let point = ((p.y << 16) | (p.x & 0xffff)) as isize;
                assert_ne!(PostMessageW(hwnd, WM_MOUSEMOVE, 1, point), 0);
            }
            WorkspaceStep::Press(p) | WorkspaceStep::Release(p) | WorkspaceStep::Click(p) => {
                let point = ((p.y << 16) | (p.x & 0xffff)) as isize;
                if !matches!(step, WorkspaceStep::Release(_)) {
                    assert_ne!(PostMessageW(hwnd, WM_LBUTTONDOWN, 1, point), 0);
                }
                if !matches!(step, WorkspaceStep::Press(_)) {
                    assert_ne!(PostMessageW(hwnd, WM_LBUTTONUP, 0, point), 0);
                }
            }
            WorkspaceStep::Key { code, ctrl, shift } => {
                let mut post = |repeated: bool| {
                    let flags = if repeated { (1 << 30) | 1 } else { 1 };
                    assert_ne!(PostMessageW(hwnd, WM_KEYDOWN, code, flags), 0);
                    keys.push_back(QueuedKey {
                        code,
                        repeated,
                        ctrl,
                        shift,
                    });
                };
                post(false);
                if shift && ctrl {
                    post(true);
                }
            }
            WorkspaceStep::Edit(label) | WorkspaceStep::Playback(label) => {
                let find = |menu, name: &str| {
                    let mut matches = (0..GetMenuItemCount(menu)).filter(|&i| {
                        let mut text = [0u16; 256];
                        let n =
                            GetMenuStringW(menu, i as u32, text.as_mut_ptr(), 256, MF_BYPOSITION);
                        n > 0 && String::from_utf16_lossy(&text[..n as usize]) == name
                    });
                    let i = matches.next().expect("missing menu entry");
                    assert!(matches.next().is_none(), "duplicate {name}");
                    assert_eq!(
                        GetMenuState(menu, i as u32, MF_BYPOSITION) & (MF_DISABLED | MF_GRAYED),
                        0
                    );
                    i
                };
                let root = GetMenu(hwnd);
                let title = if matches!(step, WorkspaceStep::Edit(_)) {
                    "&Edit"
                } else {
                    "&Playback"
                };
                let menu = GetSubMenu(root, find(root, title));
                let id = GetMenuItemID(menu, find(menu, label));
                assert!((1..=65535).contains(&id));
                SendMessageW(hwnd, WM_COMMAND, id as usize, 0);
            }
        }
    }
}

/// Send focus notifications to an isolated hidden window without activating it.
/// Each notification occupies a separate frame, with an idle frame while away.
#[cfg(feature = "menu-test")]
pub fn exercise_focus_cycle(
    pause: usize,
    update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    focus_cycle(pause, None, None, update)
}

/// Resume after focus returns and deliver Left after the requested live interval.
#[cfg(feature = "menu-test")]
pub fn exercise_focus_resume(
    pause: usize,
    retry_ms: u64,
    update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    focus_cycle(pause, Some(retry_ms), None, update)
}

/// Exercise a complete client-area click before and after resume.
#[cfg(feature = "menu-test")]
pub fn exercise_focus_click(
    pause: usize,
    retry_ms: u64,
    point: Point,
    update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    focus_cycle(pause, Some(retry_ms), Some(point), update)
}

#[cfg(feature = "menu-test")]
fn focus_cycle(
    pause: usize,
    resume_delay: Option<u64>,
    point: Option<Point>,
    update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    let key = |code| {
        vec![WorkspaceStep::Key {
            code,
            ctrl: false,
            shift: false,
        }]
    };
    let collect = || match point {
        Some(p) => vec![WorkspaceStep::Click(p)],
        None => key(37),
    };
    // Keep eight frames so the focus messages stay on frames two and four.
    let (transport, next, delay, last) = match resume_delay {
        Some(ms) => (key(pause), collect(), ms, 1),
        None => (key(82), vec![], 1, 0),
    };
    let steps = vec![
        key(pause),
        vec![],
        vec![],
        vec![],
        collect(),
        transport,
        next,
        collect(),
    ];
    run_focus_frames(
        steps,
        [5999, 1000, 8000, 1000, 1000, 9000, delay, last],
        update,
    )
}

/// Split a mouse gesture across focus loss. Release either while away or after return.
#[cfg(feature = "menu-test")]
pub fn exercise_interrupted_click(
    press: Point,
    other: Point,
    release_away: bool,
    away_ms: u64,
    update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    use WorkspaceStep::{Click, Press, Release};
    let mut steps = vec![
        vec![Press(press)],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![Click(other)],
        vec![Click(other)],
        vec![],
    ];
    steps[if release_away { 2 } else { 4 }].push(Release(press));
    run_focus_frames(steps, [5999, away_ms, 0, 0, 0, 0, 1, 1000], update)
}

#[cfg(feature = "menu-test")]
fn run_focus_frames(
    steps: Vec<Vec<WorkspaceStep>>,
    deltas: [u64; 8],
    mut update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    assert_eq!(steps.len(), deltas.len());
    let mut frames = deltas
        .into_iter()
        .zip([0, WM_KILLFOCUS, 0, WM_SETFOCUS, 0, 0, 0, 0]);
    FOCUS_MESSAGE.set(0);
    window_loop(
        "Vetorim focus check",
        &[],
        |inputs, _| {
            let (ms, expected) = frames.next().unwrap();
            assert_eq!(FOCUS_MESSAGE.replace(0), expected);
            update(inputs, ms)
        },
        WindowMode::Focus(steps.into_iter()),
        &mut None,
    )?;
    assert!(frames.next().is_none());
    Ok(())
}

/// Drop native capture without posting a button-up, then send a fresh click.
#[cfg(feature = "menu-test")]
pub fn exercise_capture_loss(
    first: Point,
    next: Point,
    retry_ms: u64,
    mut update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    use WorkspaceStep::{Click, Press};
    let steps = vec![
        vec![Press(first)],
        vec![],
        vec![Click(next)],
        vec![Click(next)],
    ];
    let mut deltas = [5999, 0, retry_ms, 1].into_iter();
    window_loop(
        "Vetorim capture check",
        &[],
        |inputs, _| update(inputs, deltas.next().unwrap()),
        WindowMode::Capture(steps.into_iter()),
        &mut None,
    )?;
    assert!(deltas.next().is_none());
    Ok(())
}

/// Exercise a slider across a transfer to a second hidden window on this thread.
#[cfg(feature = "menu-test")]
pub fn exercise_slider_transfer(
    late_release: bool,
    update: impl FnMut(&[Input]) -> Frame,
) -> Result<(), String> {
    exercise_slider_tracks(late_release, 170, 170, update)
}

/// Start a new drag on the second track and move back over the original track.
#[cfg(feature = "menu-test")]
pub fn exercise_slider_tracks(
    late_release: bool,
    first_y: i32,
    second_y: i32,
    update: impl FnMut(&[Input]) -> Frame,
) -> Result<(), String> {
    slider_transfers(first_y, second_y, late_release, Recovery::Normal, update)
}

/// Transfer capture again while the recovery slider is still moving.
#[cfg(feature = "menu-test")]
pub fn exercise_slider_retransfer(
    first_y: i32,
    second_y: i32,
    late: [bool; 2],
    update: impl FnMut(&[Input]) -> Frame,
) -> Result<(), String> {
    slider_transfers(
        first_y,
        second_y,
        late[0],
        Recovery::Transfer(late[1]),
        update,
    )
}

#[cfg(feature = "menu-test")]
pub fn exercise_slider_late_release(
    first_y: i32,
    second_y: i32,
    update: impl FnMut(&[Input]) -> Frame,
) -> Result<(), String> {
    slider_transfers(first_y, second_y, false, Recovery::LateRelease, update)
}

#[cfg(feature = "menu-test")]
pub fn exercise_slider_batch(
    first_y: i32,
    second_y: i32,
    release_first: bool,
    interleave_move: bool,
    update: impl FnMut(&[Input]) -> Frame,
) -> Result<(), String> {
    slider_transfers(
        first_y,
        second_y,
        false,
        Recovery::Batch {
            release_first,
            interleave_move,
        },
        update,
    )
}

#[cfg(feature = "menu-test")]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SliderFocus {
    AfterPress,
    BetweenMoves,
    RestoreBetweenMoves,
}

#[cfg(feature = "menu-test")]
pub fn exercise_slider_focus(
    first_y: i32,
    second_y: i32,
    late: bool,
    focus: SliderFocus,
    mut update: impl FnMut(&[Input]) -> Frame,
) -> Result<(), String> {
    FOCUS_MESSAGE.set(0);
    let mut step = 0;
    slider_transfers(
        first_y,
        second_y,
        false,
        Recovery::Focus { late, focus },
        |inputs| {
            let restore_early = focus == SliderFocus::RestoreBetweenMoves;
            if restore_early && step == 4 {
                FOCUS_TRACE.set(Some(Vec::new()));
            }
            if restore_early && step == 5 {
                assert_eq!(
                    FOCUS_TRACE.take().unwrap(),
                    [
                        WM_LBUTTONDOWN,
                        WM_MOUSEMOVE,
                        WM_KILLFOCUS,
                        WM_SETFOCUS,
                        WM_MOUSEMOVE,
                    ]
                );
            }
            let expected = match step {
                5 if restore_early => WM_SETFOCUS,
                6 if restore_early => 0,
                3 | 5 => WM_KILLFOCUS,
                4 | 6 => WM_SETFOCUS,
                _ => 0,
            };
            assert_eq!(FOCUS_MESSAGE.replace(0), expected);
            step += 1;
            update(inputs)
        },
    )
}

#[cfg(feature = "menu-test")]
enum Recovery {
    Focus {
        late: bool,
        focus: SliderFocus,
    },
    Batch {
        release_first: bool,
        interleave_move: bool,
    },
    Normal,
    Transfer(bool),
    LateRelease,
}

#[cfg(feature = "menu-test")]
enum CaptureCheck {
    Free,
    Stage,
    Transfer,
    Other,
    DropOther,
}

#[cfg(feature = "menu-test")]
fn slider_transfers(
    first_y: i32,
    second_y: i32,
    late_release: bool,
    recovery: Recovery,
    mut update: impl FnMut(&[Input]) -> Frame,
) -> Result<(), String> {
    use WorkspaceStep::{Click, HeldMove, Press, Release};
    struct Peer(HWND);
    impl Drop for Peer {
        fn drop(&mut self) {
            // SAFETY: this test owns the static control on the current thread.
            unsafe {
                DestroyWindow(self.0);
            }
        }
    }
    // SAFETY: built-in class, no parent, no activation, valid static strings.
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            w!("STATIC"),
            w!("Vetorim capture peer"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null(),
        )
    };
    if hwnd.is_null() {
        return Err(std::io::Error::last_os_error().to_string());
    }
    let peer = Peer(hwnd);
    use CaptureCheck::{DropOther, Free, Other, Stage, Transfer};
    let p = |x| Point { x, y: first_y };
    let q = |x| Point { x, y: second_y };
    // Check ownership before dispatching each batch, including both stale moves.
    let mut frames = vec![
        (Free, vec![Press(p(300))]),
        (Stage, vec![HeldMove(p(450))]),
        (Transfer, vec![HeldMove(p(700))]),
        (
            Other,
            if late_release {
                vec![Release(p(700))]
            } else {
                vec![]
            },
        ),
        (DropOther, vec![HeldMove(p(600))]),
    ];
    if let Recovery::Focus { late, focus } = recovery {
        use WorkspaceStep::{LoseFocus, RestoreFocus};
        // The first focus loss must leave the peer's capture untouched.
        frames[3].1.push(LoseFocus);
        frames[4].1.insert(0, RestoreFocus);
        let mut batch = vec![Press(q(550))];
        if focus != SliderFocus::AfterPress {
            batch.push(HeldMove(q(625)));
        }
        batch.push(LoseFocus);
        let mut next = Vec::new();
        if focus == SliderFocus::RestoreBetweenMoves {
            batch.push(RestoreFocus);
        } else {
            next.push(RestoreFocus);
        }
        batch.push(HeldMove(p(500)));
        next.push(HeldMove(q(700)));
        frames.extend([
            (Free, batch),
            (Free, next),
            (Free, if late { vec![Release(p(350))] } else { vec![] }),
            (Free, vec![Press(q(400))]),
            (Stage, vec![HeldMove(p(500))]),
            (Stage, vec![Release(p(500))]),
            (Free, vec![HeldMove(q(200))]),
            (Free, vec![Click(p(200))]),
        ]);
    } else if let Recovery::Batch {
        release_first,
        interleave_move,
    } = recovery
    {
        let mut batch = if release_first {
            vec![Release(p(350)), Press(q(550))]
        } else {
            vec![Press(q(550)), Release(p(350))]
        };
        if interleave_move {
            batch.insert(1, HeldMove(p(500)));
        }
        let owner = || if release_first { Stage } else { Free };
        frames.extend([
            (Free, batch),
            (owner(), vec![HeldMove(p(700))]),
            (owner(), vec![Release(q(200))]),
            (Free, vec![HeldMove(q(300))]),
            (Free, vec![Click(p(200))]),
            (Free, vec![Click(q(400))]),
        ]);
    } else {
        frames.extend([(Free, vec![Press(q(550))]), (Stage, vec![HeldMove(p(700))])]);
        if let Recovery::LateRelease = recovery {
            frames.extend([
                (Stage, vec![Release(p(350))]),
                (Free, vec![HeldMove(q(200))]),
                (Free, vec![Release(q(200))]),
                (Free, vec![HeldMove(p(300))]),
                (Free, vec![Press(q(400))]),
                (Stage, vec![HeldMove(p(500))]),
                (Stage, vec![Release(p(500))]),
                (Free, vec![Click(p(200))]),
            ]);
        } else if let Recovery::Transfer(late) = recovery {
            frames.extend([
                (Transfer, vec![HeldMove(q(200))]),
                (Other, if late { vec![Release(q(200))] } else { vec![] }),
                (DropOther, vec![HeldMove(p(350))]),
                (Free, vec![Press(p(400))]),
                (Stage, vec![HeldMove(q(500))]),
                (Stage, vec![Release(q(500))]),
                (Free, vec![Click(q(300))]),
                (Free, vec![Click(p(200))]),
            ]);
        } else {
            frames.extend([(Stage, vec![Release(p(700))]), (Free, vec![Click(p(200))])]);
        }
    }
    let (mut checks, steps): (Vec<_>, Vec<_>) = frames.into_iter().unzip();
    checks.push(Free); // Check ownership once more before window destruction.
    window_loop(
        "Vetorim slider transfer",
        &[],
        |inputs, _| update(inputs),
        WindowMode::Transfer(steps.into_iter(), peer.0, checks.into_iter()),
        &mut None,
    )
}

enum WindowMode {
    #[cfg(feature = "menu-test")]
    Transfer(
        std::vec::IntoIter<Vec<WorkspaceStep>>,
        HWND,
        std::vec::IntoIter<CaptureCheck>,
    ),
    #[cfg(feature = "menu-test")]
    Capture(std::vec::IntoIter<Vec<WorkspaceStep>>),
    #[cfg(feature = "menu-test")]
    Focus(std::vec::IntoIter<Vec<WorkspaceStep>>),
    #[cfg(feature = "menu-test")]
    Exercise(std::vec::IntoIter<Vec<WorkspaceStep>>),
    Visible,
    #[cfg(test)]
    Smoke,
    #[cfg(test)]
    Scrub,
    #[cfg(test)]
    Toolbar,
    #[cfg(feature = "menu-test")]
    FileItem(&'static str),
}

/// Resolve a label on the attached native File menu and collect the delivered events.
/// No command is dispatched to another process or to a visible window.
#[cfg(feature = "menu-test")]
pub fn dispatch_file_item(menus: Menus, label: &'static str) -> Result<Vec<Input>, String> {
    let mut received = Vec::new();
    window_loop(
        "Vetorim menu check",
        menus,
        |inputs, _| {
            received.extend_from_slice(inputs);
            Frame {
                dirty: false,
                active_point: None,
                path: None,
                background: 0,
                figures: vec![],
                selected: None,
                status: String::new(),
            }
        },
        WindowMode::FileItem(label),
        &mut None,
    )?;
    Ok(received)
}

#[cfg(any(test, feature = "menu-test"))]
fn window_loop(
    title: &str,
    menus: Menus,
    mut update: impl FnMut(&[Input], u64) -> Frame,
    mode: WindowMode,
    renderer: &mut Option<Offscreen>,
) -> Result<(), String> {
    timeline_loop(
        title,
        menus,
        |inputs, ms| (update(inputs, ms), None),
        mode,
        renderer,
    )
}

fn timeline_loop(
    title: &str,
    menus: Menus,
    mut update: impl FnMut(&[Input], u64) -> (Frame, Option<PreviewTimeline>),
    mode: WindowMode,
    renderer: &mut Option<Offscreen>,
) -> Result<(), String> {
    workspace_loop(
        title,
        menus,
        |inputs, ms| {
            let (frame, rail) = update(inputs, ms);
            (frame, rail, None)
        },
        mode,
        renderer,
        0,
    )
}

fn workspace_loop(
    title: &str,
    menus: Menus,
    mut update: impl FnMut(&[Input], u64) -> (Frame, Option<PreviewTimeline>, Option<CommandBar>),
    mode: WindowMode,
    renderer: &mut Option<Offscreen>,
    header: i32,
) -> Result<(), String> {
    let width = WIDTH + if header > 0 { toolbar::PANEL } else { 0 };
    let smoke = !matches!(mode, WindowMode::Visible);
    // SAFETY: UTF-16 strings remain valid throughout the calls. GDI objects are
    // deselected before destruction. No handle escapes this loop.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(window),
            hInstance: instance,
            lpszClassName: w!("VetorimWindow"),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..Default::default()
        };
        RegisterClassW(&class);
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: HEIGHT + BAR + header,
        };
        AdjustWindowRect(&mut rect, style, i32::from(!menus.is_empty()));
        let name: Vec<_> = title.encode_utf16().chain([0]).collect();
        let hwnd = CreateWindowExW(
            0,
            class.lpszClassName,
            name.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            rect.right - rect.left,
            rect.bottom - rect.top,
            null_mut(),
            null_mut(),
            instance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        if let Err(e) = attach_menus(hwnd, menus) {
            DestroyWindow(hwnd);
            return Err(e);
        }
        let screen = GetDC(hwnd);
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, width, HEIGHT + BAR + header);
        ReleaseDC(hwnd, screen);
        if dc.is_null() || bitmap.is_null() {
            DeleteObject(bitmap);
            DeleteDC(dc);
            DestroyWindow(hwnd);
            return Err("Could not create the graphics buffer".into());
        }
        let original = SelectObject(dc, bitmap);
        let font = CreateFontW(-16, 0, 0, 0, 500, 0, 0, 0, 1, 0, 0, 5, 0, w!("Segoe UI"));
        let initial_font = SelectObject(dc, font);
        #[cfg(test)]
        let root_menu = GetMenu(hwnd);
        #[cfg(test)]
        if smoke {
            assert_eq!(root_menu.is_null(), menus.is_empty());
            if !menus.is_empty() {
                assert_eq!(GetMenuItemCount(root_menu), menus.len() as i32);
                assert_eq!(GetMenuItemID(GetSubMenu(root_menu, 0), 0), 1);
            }
            let mut client = RECT::default();
            assert_ne!(GetClientRect(hwnd, &mut client), 0);
            assert_eq!(
                (client.right, client.bottom),
                (width, HEIGHT + BAR + header)
            );
        }
        #[cfg(feature = "menu-test")]
        if let WindowMode::FileItem(label) = mode {
            assert_eq!(IsWindowVisible(hwnd), 0);
            let file = GetSubMenu(GetMenu(hwnd), 0);
            for index in 0..GetMenuItemCount(file) {
                let mut text = [0u16; 256];
                let len = GetMenuStringW(
                    file,
                    index as u32,
                    text.as_mut_ptr(),
                    text.len() as i32,
                    MF_BYPOSITION,
                );
                if len > 0 && String::from_utf16_lossy(&text[..len as usize]) == label {
                    let id = GetMenuItemID(file, index);
                    SendMessageW(hwnd, WM_COMMAND, id as usize, 0);
                }
            }
        }
        #[cfg(test)]
        if matches!(mode, WindowMode::Smoke) {
            assert_eq!(IsWindowVisible(hwnd), 0);
            if menus.is_empty() {
                // Exercise synchronous notifications while keeping the test window hidden.
                RESET_CLOCK.set(false);
                SendMessageW(hwnd, WM_SIZE, SIZE_MINIMIZED as usize, 0);
                SendMessageW(hwnd, WM_SIZE, SIZE_RESTORED as usize, 0);
                assert!(RESET_CLOCK.replace(false));
                SendMessageW(hwnd, WM_EXITSIZEMOVE, 0, 0);
                assert!(RESET_CLOCK.get());
            }
            assert_ne!(PostMessageW(hwnd, WM_KEYDOWN, 32, 0), 0);
            if !menus.is_empty() {
                SendMessageW(hwnd, WM_COMMAND, 1, 0);
                SendMessageW(hwnd, WM_EXITMENULOOP, 0, 0);
                SendMessageW(hwnd, WM_COMMAND, 65535, 0);
                // Interleave queued shortcuts with synchronous popup selections.
                let playback = GetSubMenu(root_menu, 2);
                assert_eq!(GetMenuItemCount(playback), 5);
                for (index, key) in [32, 70, 78, 66, 82].into_iter().enumerate() {
                    assert_ne!(PostMessageW(hwnd, WM_KEYDOWN, key, 0), 0);
                    assert_ne!(PostMessageW(hwnd, WM_KEYDOWN, key, 1 << 30), 0);
                    let id = GetMenuItemID(playback, (index as i32 + 2) % 5);
                    SendMessageW(hwnd, WM_COMMAND, id as usize, 0);
                }
            }
        }
        if !smoke {
            ShowWindow(hwnd, SW_SHOW);
        }
        #[cfg(feature = "menu-test")]
        let mut mode = mode;
        #[cfg(feature = "menu-test")]
        if matches!(mode, WindowMode::Exercise(_)) {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            assert_ne!(IsWindowVisible(hwnd), 0);
        }
        let mut clock = FrameClock::new(Instant::now());
        #[cfg(test)]
        if smoke {
            clock.last -= Duration::from_secs(5);
        }
        let mut inputs = Vec::new();
        let mut targeting = false;
        #[cfg(test)]
        let mut batch = 0;
        let mut rail = None;
        let mut scrubbing = false;
        let mut marker_drag: Option<MarkerDrag> = None;
        let mut bar: Option<CommandBar> = None;
        let mut pressed: Option<(usize, CommandBar)> = None;
        let mut cancelled = false;
        let mut pending_button: Option<(usize, CommandBar)> = None;
        let mut secondary_release = None;
        'frames: loop {
            #[cfg(feature = "menu-test")]
            if let WindowMode::Focus(steps) = &mode {
                assert_eq!(IsWindowVisible(hwnd), 0);
                match steps.len() {
                    7 => {
                        SendMessageW(hwnd, WM_KILLFOCUS, 0, 0);
                    }
                    5 => {
                        SendMessageW(hwnd, WM_SETFOCUS, 0, 0);
                    }
                    _ => {}
                }
            }
            #[cfg(feature = "menu-test")]
            if let WindowMode::Capture(steps) = &mode {
                assert_eq!(IsWindowVisible(hwnd), 0);
                if steps.len() == 3 {
                    assert_eq!(GetCapture(), hwnd);
                    assert_ne!(ReleaseCapture(), 0);
                }
                assert!(GetCapture().is_null());
            }
            #[cfg(feature = "menu-test")]
            if let WindowMode::Transfer(_, peer, checks) = &mut mode {
                assert_ne!(hwnd, *peer);
                assert_eq!(IsWindowVisible(hwnd), 0);
                assert_eq!(IsWindowVisible(*peer), 0);
                match checks.next().unwrap() {
                    CaptureCheck::Stage => assert_eq!(GetCapture(), hwnd),
                    CaptureCheck::Transfer => {
                        assert_eq!(SetCapture(*peer), hwnd);
                        assert_eq!(GetCapture(), *peer);
                        // A press addressed to the peer must not start a new stage drag.
                        let point = (170 << 16) | 200;
                        assert_ne!(PostMessageW(*peer, WM_LBUTTONDOWN, 1, point), 0);
                        assert_ne!(PostMessageW(*peer, WM_LBUTTONUP, 0, point), 0);
                    }
                    CaptureCheck::Other => assert_eq!(GetCapture(), *peer),
                    CaptureCheck::DropOther => {
                        assert_eq!(GetCapture(), *peer, "A stale release stole peer capture");
                        assert_ne!(ReleaseCapture(), 0);
                        assert!(GetCapture().is_null());
                    }
                    CaptureCheck::Free => assert!(GetCapture().is_null()),
                }
            }
            #[cfg(feature = "menu-test")]
            let mut keys = if let WindowMode::Exercise(steps)
            | WindowMode::Transfer(steps, _, _)
            | WindowMode::Focus(steps)
            | WindowMode::Capture(steps) = &mut mode
            {
                let Some(batch) = steps.next() else {
                    assert_ne!(DestroyWindow(hwnd), 0);
                    let mut quit = MSG::default();
                    assert_ne!(
                        PeekMessageW(&mut quit, null_mut(), WM_QUIT, WM_QUIT, PM_REMOVE),
                        0
                    );
                    assert_eq!(quit.message, WM_QUIT);
                    break;
                };
                let mut pending = std::collections::VecDeque::new();
                for step in batch {
                    exercise_step(hwnd, step, &mut pending);
                }
                Some(pending)
            } else {
                None
            };
            #[cfg(test)]
            if matches!(mode, WindowMode::Toolbar) {
                let post = |msg, flags, x: i32, y: i32| {
                    let point = ((y as u16 as u32) << 16) | (x as u16 as u32);
                    assert_ne!(PostMessageW(hwnd, msg, flags, point as isize), 0);
                };
                match batch {
                    1 => {
                        post(WM_LBUTTONDOWN, 1, 150, 24);
                        post(WM_LBUTTONUP, 0, 150, 24);
                    }
                    2 => {
                        post(WM_LBUTTONDOWN, 1, 250, 24);
                        post(WM_MOUSEMOVE, 1, 260, 120);
                        post(WM_LBUTTONUP, 0, 260, 120);
                    }
                    3 => {
                        post(WM_LBUTTONDOWN, 1, 70, header);
                        post(WM_LBUTTONUP, 0, 70, header);
                    }
                    4 => {
                        post(WM_LBUTTONDOWN, 1, 450, RAIL_TOP + header);
                        post(WM_LBUTTONUP, 0, 450, RAIL_TOP + header);
                    }
                    5 => post(WM_LBUTTONDOWN, 1, 250, 24),
                    6 => {
                        ReleaseCapture();
                        post(WM_LBUTTONUP, 0, 250, 24);
                    }
                    7 => {
                        post(WM_LBUTTONDOWN, 1, 150, 24);
                        post(WM_KEYDOWN, 32, 0, 0);
                    }
                    8 => {
                        post(WM_LBUTTONUP, 0, 150, 24);
                        post(WM_LBUTTONDOWN, 1, 200, 24);
                        post(WM_LBUTTONUP, 0, 250, 150);
                    }
                    9 => {
                        for x in [250, 350] {
                            post(WM_LBUTTONDOWN, 1, x, 24);
                            post(WM_LBUTTONUP, 0, x, 24);
                        }
                    }
                    11 => {
                        post(WM_KEYDOWN, 16, 0, 0);
                        post(WM_LBUTTONDOWN, 1, 350, 24);
                        post(WM_LBUTTONUP, 0, 350, 24);
                    }
                    13 | 14 => {
                        let (first, second, down, up, other, release) = if batch == 13 {
                            (
                                1,
                                2,
                                WM_LBUTTONDOWN,
                                WM_LBUTTONUP,
                                WM_RBUTTONDOWN,
                                WM_RBUTTONUP,
                            )
                        } else {
                            (
                                2,
                                1,
                                WM_RBUTTONDOWN,
                                WM_RBUTTONUP,
                                WM_LBUTTONDOWN,
                                WM_LBUTTONUP,
                            )
                        };
                        post(down, first, 450, 100 + header);
                        post(other, first | second, 150, 24);
                        post(release, first, 150, 24);
                        post(WM_MOUSEMOVE, first, 480, 125 + header);
                        post(up, 0, 480, 125 + header);
                    }
                    15 => {
                        post(WM_KEYDOWN, 32, 0, 0);
                        post(WM_LBUTTONDOWN, 1, 250, 24);
                        post(WM_LBUTTONUP, 0, 250, 24);
                    }
                    17 => {
                        post(WM_LBUTTONDOWN, 1, WIDTH + 210, 160);
                        post(WM_LBUTTONUP, 0, WIDTH + 210, 160);
                        post(WM_KEYDOWN, 32, 0, 0);
                    }
                    18 => {
                        post(WM_LBUTTONDOWN, 1, WIDTH + 210, 160);
                        post(WM_LBUTTONUP, 0, WIDTH + 210, 160);
                    }
                    19 => {
                        post(WM_LBUTTONDOWN, 1, WIDTH + 210, 160);
                        post(WM_KEYDOWN, 9, 0, 0);
                    }
                    20 => {
                        post(WM_LBUTTONUP, 0, WIDTH + 210, 160);
                        post(WM_RBUTTONDOWN, 2, WIDTH + 18, 116);
                        post(WM_RBUTTONUP, 0, WIDTH + 18, 116);
                        post(WM_LBUTTONDOWN, 1, WIDTH + 210, 160);
                        post(WM_LBUTTONUP, 0, 110, 160);
                    }
                    22..=24 => {
                        let (x, y) = match batch {
                            22 => (80, 449),
                            23 => (220, 412),
                            _ => (170, 412),
                        };
                        post(WM_LBUTTONDOWN, 1, WIDTH + x, y);
                        post(WM_LBUTTONUP, 0, WIDTH + x, y);
                    }
                    25 => {
                        post(WM_LBUTTONDOWN, 1, WIDTH + 50, 449);
                        post(WM_KEYDOWN, 9, 0, 0);
                        post(WM_LBUTTONUP, 0, WIDTH + 50, 449);
                    }
                    27..=31 => {
                        let y = header + RAIL_TOP + 8;
                        post(WM_LBUTTONDOWN, 1, marker_x(250), y);
                        if batch != 27 {
                            post(WM_MOUSEMOVE, 1, marker_x(375), y);
                        }
                        match batch {
                            27 => post(WM_LBUTTONUP, 0, marker_x(250) + 1, y),
                            28 => post(WM_LBUTTONUP, 0, marker_x(375), y),
                            29 | 30 => {
                                post(WM_KEYDOWN, if batch == 29 { 27 } else { 9 }, 0, 0);
                                post(WM_LBUTTONUP, 0, marker_x(375), y);
                            }
                            _ => {}
                        }
                    }
                    32 => {
                        assert_eq!(GetCapture(), hwnd);
                        ReleaseCapture();
                        post(WM_LBUTTONUP, 0, 900, header + RAIL_TOP);
                    }
                    21 => {
                        post(WM_LBUTTONDOWN, 1, WIDTH + 60, 350);
                        post(WM_LBUTTONUP, 0, WIDTH + 60, 350);
                    }
                    _ => {}
                }
                batch += 1;
            }
            #[cfg(test)]
            if matches!(mode, WindowMode::Scrub) {
                let post = |msg, flags, x: i32, y: i32| {
                    let point = ((y as u16 as u32) << 16) | (x as u16 as u32);
                    assert_ne!(PostMessageW(hwnd, msg, flags, point as isize), 0);
                };
                match batch {
                    0 => post(WM_LBUTTONDOWN, 1, 450, RAIL_TOP),
                    1 => post(WM_LBUTTONDOWN, 1, 450, RAIL_TOP + 5),
                    2 => {
                        assert_eq!(GetCapture(), hwnd);
                        post(WM_MOUSEMOVE, 1, 700, 80);
                        post(WM_MOUSEMOVE, 1, 999, 70);
                    }
                    3 => post(WM_LBUTTONUP, 0, -100, 20),
                    4 => {
                        assert!(GetCapture().is_null());
                        post(WM_LBUTTONDOWN, 1, 70, 40);
                        post(WM_MOUSEMOVE, 1, 200, RAIL_TOP);
                        post(WM_LBUTTONUP, 0, 200, RAIL_TOP);
                    }
                    _ => {}
                }
                batch += 1;
            }
            inputs.clear();
            // Deliver queued clicks in order after confirming the previous
            // command did not replace the toolbar.
            if let Some((index, original)) = pending_button.take()
                && toolbar::matches_target(index, bar.as_ref(), &original)
            {
                inputs.push(toolbar::action(&original, index));
            }
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                // The thread queue also contains mouse events for other windows.
                if msg.hwnd != hwnd && (WM_MOUSEFIRST..=WM_MOUSELAST).contains(&msg.message) {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                    continue;
                }
                let client = Point {
                    x: msg.lParam as i16 as i32,
                    y: (msg.lParam >> 16) as i16 as i32,
                };
                let p = Point {
                    x: client.x,
                    y: client.y - header,
                };
                if marker_drag.is_some()
                    && (GetCapture() != hwnd
                        || matches!(
                            msg.message,
                            WM_KEYDOWN | WM_SYSKEYDOWN | MENU_EVENT | WM_CANCELMODE | WM_KILLFOCUS
                        ))
                {
                    marker_drag = None;
                    cancelled = true;
                    if GetCapture() == hwnd {
                        ReleaseCapture();
                    }
                    if msg.message == WM_KEYDOWN && msg.wParam == 27 {
                        continue;
                    }
                }
                if pressed.is_some() && GetCapture() != hwnd {
                    pressed = None;
                    cancelled = true;
                }
                if msg.message == WM_LBUTTONDOWN {
                    cancelled = false;
                }
                if (scrubbing || targeting) && GetCapture() != hwnd {
                    targeting = false;
                    scrubbing = false;
                }
                if header > 0 {
                    if secondary_release == Some(msg.message) {
                        secondary_release = None;
                        continue;
                    }
                    // Only the button that began capture owns its release.
                    if GetCapture() == hwnd
                        && matches!(msg.message, WM_LBUTTONDOWN | WM_RBUTTONDOWN)
                    {
                        if (msg.message == WM_LBUTTONDOWN) == targeting {
                            secondary_release = Some(if targeting {
                                WM_LBUTTONUP
                            } else {
                                WM_RBUTTONUP
                            });
                        }
                        continue;
                    }
                    if matches!(msg.message, WM_LBUTTONDOWN | WM_RBUTTONDOWN) {
                        secondary_release = None;
                    }
                }
                match msg.message {
                    WM_MOUSEMOVE if cancelled && msg.wParam & 1 != 0 => {}
                    WM_LBUTTONUP if cancelled => {
                        cancelled = false;
                    }
                    WM_LBUTTONUP if pressed.is_some() => {
                        let (index, original) = pressed.take().unwrap();
                        ReleaseCapture();
                        if toolbar::matches_target(index, bar.as_ref(), &original)
                            && toolbar::control(client, &original) == Some(index)
                        {
                            if !inputs.is_empty() {
                                pending_button = Some((index, original));
                                break;
                            }
                            inputs.push(toolbar::action(&original, index));
                        }
                    }
                    WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_RBUTTONUP
                        if pressed.is_some() => {}
                    WM_LBUTTONDOWN
                        if header > 0 && (p.y < 0 || p.x >= WIDTH) && GetCapture().is_null() =>
                    {
                        cancelled = true;
                        if let Some(current) = bar.as_ref()
                            && let Some(index) = toolbar::control(client, current)
                        {
                            SetCapture(hwnd);
                            if GetCapture() == hwnd {
                                cancelled = false;
                                pressed = Some((index, current.clone()));
                            }
                        }
                    }
                    WM_RBUTTONDOWN | WM_RBUTTONUP | WM_LBUTTONUP
                        if header > 0 && (p.y < 0 || p.x >= WIDTH) && GetCapture().is_null() => {}
                    WM_MOUSEMOVE if marker_drag.is_some() => {
                        if let Some(drag) = &mut marker_drag {
                            drag.x = p.x;
                        }
                    }
                    WM_LBUTTONUP if marker_drag.is_some() => {
                        let mut drag = marker_drag.take().unwrap();
                        drag.x = p.x;
                        ReleaseCapture();
                        if inputs.is_empty() {
                            inputs.push(Input::TimeMarker {
                                index: drag.index,
                                position: drag.position(),
                            });
                        }
                    }
                    WM_LBUTTONDOWN
                        if (RAIL_TOP..HEIGHT + BAR).contains(&p.y)
                            && bar.as_ref().is_some_and(|b| b.keyframes.is_some())
                            && GetCapture().is_null() =>
                    {
                        cancelled = true;
                        if inputs.is_empty()
                            && let Some(track) = bar.as_ref().and_then(|b| b.keyframes.as_ref())
                            && let Input::InspectDestination(index) =
                                scrub(p.x, Some(&design_rail(track)))
                        {
                            SetCapture(hwnd);
                            if GetCapture() == hwnd {
                                cancelled = false;
                                marker_drag = Some(MarkerDrag {
                                    track: track.clone(),
                                    index,
                                    start: p.x,
                                    x: p.x,
                                });
                            }
                        }
                    }
                    WM_LBUTTONDOWN
                        if rail.is_some()
                            && (RAIL_TOP..HEIGHT + BAR).contains(&p.y)
                            && !targeting
                            && GetCapture().is_null() =>
                    {
                        SetCapture(hwnd);
                        scrubbing = GetCapture() == hwnd;
                        inputs.push(scrub(p.x, rail.as_ref()));
                    }
                    WM_MOUSEMOVE if scrubbing => {
                        if matches!(
                            inputs.last(),
                            Some(Input::SeekPermille(_) | Input::InspectDestination(_))
                        ) {
                            inputs.pop();
                        }
                        inputs.push(scrub(p.x, rail.as_ref()));
                    }
                    WM_LBUTTONUP if scrubbing => {
                        inputs.push(scrub(p.x, rail.as_ref()));
                        scrubbing = false;
                        ReleaseCapture();
                    }
                    WM_RBUTTONDOWN | WM_RBUTTONUP if scrubbing => {}
                    MENU_EVENT if msg.hwnd == hwnd => {
                        if let Some(input) = command(menus, msg.wParam) {
                            inputs.push(input);
                        }
                    }
                    WM_QUIT => break 'frames,
                    WM_LBUTTONDOWN if p.y < HEIGHT => {
                        SetCapture(hwnd);
                        inputs.push(left_press(!menus.is_empty(), msg.wParam, p))
                    }
                    WM_RBUTTONDOWN if p.y < HEIGHT => {
                        targeting = true;
                        SetCapture(hwnd);
                        inputs.push(Input::Target(p))
                    }
                    WM_MOUSEMOVE if targeting && msg.wParam & 2 != 0 => {
                        inputs.push(Input::TargetDrag(p))
                    }
                    WM_MOUSEMOVE if msg.wParam & 1 != 0 && GetCapture() == hwnd => {
                        inputs.push(Input::Drag(p))
                    }
                    WM_LBUTTONUP | WM_RBUTTONUP => {
                        targeting = false;
                        // A delayed release belongs to this gesture, never to the new owner.
                        if GetCapture() == hwnd {
                            ReleaseCapture();
                        }
                        inputs.push(Input::Up)
                    }
                    WM_KEYDOWN => {
                        // Dequeuing messages can refresh keyboard state. Scope the
                        // synthetic modifiers to the actual dispatch of this key.
                        #[cfg(feature = "menu-test")]
                        let _saved = keys.as_mut().map(|queue| {
                            let key = queue.pop_front().expect("unexpected key");
                            assert_eq!(msg.hwnd, hwnd);
                            assert_eq!(msg.wParam, key.code);
                            assert_eq!(msg.lParam & (1 << 30) != 0, key.repeated);
                            test_modifiers(key.ctrl, key.shift)
                        });
                        inputs.extend(window_key_input(
                            msg.wParam,
                            msg.lParam & (1 << 30) != 0,
                            |key| GetKeyState(key as i32) < 0,
                        ));
                    }
                    _ => {}
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            #[cfg(feature = "menu-test")]
            if let Some(queue) = keys {
                assert!(queue.is_empty(), "undelivered test key");
                assert!(!CLOSING.get() && IsIconic(hwnd) == 0);
            }
            let now = Instant::now();
            let iconic = IsIconic(hwnd) != 0;
            let ms = elapsed_ms(&mut clock, now, iconic);
            if iconic && inputs.is_empty() && !CLOSING.get() {
                std::thread::sleep(Duration::from_millis(32));
                continue;
            }
            let previous_capture = STAGE_CAPTURE.replace(GetCapture() == hwnd);
            let (mut frame, timeline, next_bar) = update(&inputs, ms);
            STAGE_CAPTURE.set(previous_capture);
            if let Some(drag) = &marker_drag
                && (GetCapture() != hwnd
                    || next_bar.as_ref().and_then(|b| b.keyframes.as_ref()) != Some(&drag.track))
            {
                marker_drag = None;
                cancelled = true;
                if GetCapture() == hwnd {
                    ReleaseCapture();
                }
            }
            if pressed
                .as_ref()
                .is_some_and(|(i, b)| !toolbar::matches_target(*i, next_bar.as_ref(), b))
            {
                pressed = None;
                cancelled = true;
                if GetCapture() == hwnd {
                    ReleaseCapture();
                }
            }
            bar = next_bar;
            rail = timeline;
            if scrubbing && rail.is_none() {
                scrubbing = false;
                if GetCapture() == hwnd {
                    ReleaseCapture();
                }
            }
            if CLOSING.replace(false) {
                if !frame.dirty
                    || MessageBoxW(
                        hwnd,
                        w!("Discard unsaved changes? Choose No to return and press S to save."),
                        w!("Vetorim Studio"),
                        MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
                    ) == IDYES
                {
                    DestroyWindow(hwnd);
                    continue;
                }
                RESET_CLOCK.set(true);
            }
            #[cfg(test)]
            let close = match mode {
                WindowMode::Scrub => batch >= 5,
                WindowMode::Toolbar => batch >= 33,
                _ => true,
            };
            #[cfg(not(test))]
            let close = true;
            #[cfg(feature = "menu-test")]
            let close = close
                && !matches!(
                    mode,
                    WindowMode::Exercise(_)
                        | WindowMode::Focus(_)
                        | WindowMode::Capture(_)
                        | WindowMode::Transfer(..)
                );
            if smoke && close {
                SendMessageW(hwnd, WM_SYSCOMMAND, SC_CLOSE as usize, 0);
            }
            if IsIconic(hwnd) == 0 {
                let design = bar
                    .as_ref()
                    .and_then(|b| b.keyframes.as_ref())
                    .map(|track| {
                        if let Some(drag) = &marker_drag {
                            let mut draft = track.clone();
                            draft.active = drag.index;
                            if let Some(value) = drag.position() {
                                draft.weights = track.retimed(drag.index, value);
                            }
                            frame.status = format!(
                                "Stop {}   |   {} / {} ms   |   Release to apply   Esc to cancel",
                                draft.active + 1,
                                draft.arrival(draft.active),
                                draft.period
                            );
                            design_rail(&draft)
                        } else {
                            design_rail(track)
                        }
                    });
                paint_frame(dc, &frame, renderer, rail.as_ref().or(design.as_ref()));
                let dst = GetDC(hwnd);
                if let Some(strip) = &bar {
                    let mut mouse = POINT::default();
                    let hot =
                        if GetCursorPos(&mut mouse) != 0 && ScreenToClient(hwnd, &mut mouse) != 0 {
                            toolbar::control(
                                Point {
                                    x: mouse.x,
                                    y: mouse.y,
                                },
                                strip,
                            )
                        } else {
                            None
                        };
                    toolbar::draw(dc, strip, hot, pressed.as_ref().map(|s| s.0));
                    #[cfg(test)]
                    if matches!(mode, WindowMode::Toolbar) && batch == 1 {
                        assert_eq!(GetPixel(dc, marker_x(250), RAIL_TOP + 8), color(0xffcf43));
                        assert_eq!(GetPixel(dc, marker_x(500), RAIL_TOP + 8), color(0xe7adff));
                        assert_eq!(GetPixel(dc, WIDTH + 11, 450), color(0x50ffdb));
                        assert_eq!(GetPixel(dc, WIDTH + 30, 350), color(0x86fff0));
                        assert_eq!(
                            GetPixel(dc, WIDTH + toolbar::PANEL - 1, HEIGHT + BAR + header - 1),
                            color(0x151f32)
                        );
                        toolbar::draw(dc, strip, Some(1), None);
                        assert_eq!(GetPixel(dc, 110, HEIGHT + BAR + 20), color(0x50ffdb));
                        assert_eq!(GetPixel(dc, 208, HEIGHT + BAR + 20), color(0x415577));
                        toolbar::draw(dc, strip, Some(1), Some(1));
                        assert_eq!(GetPixel(dc, 208, HEIGHT + BAR + 20), color(0xffcf43));
                    }
                    BitBlt(
                        dst,
                        WIDTH,
                        0,
                        toolbar::PANEL,
                        HEIGHT + BAR + header,
                        dc,
                        WIDTH,
                        0,
                        SRCCOPY,
                    );
                    BitBlt(dst, 0, 0, WIDTH, header, dc, 0, HEIGHT + BAR, SRCCOPY);
                }
                let _presented = BitBlt(dst, 0, header, WIDTH, HEIGHT + BAR, dc, 0, 0, SRCCOPY);
                #[cfg(feature = "menu-test")]
                if matches!(mode, WindowMode::Exercise(_)) {
                    assert_ne!(_presented, 0);
                    // The front rectangle remains visible when preview hides selection.
                    let rect = frame.figures.last().unwrap();
                    let x = rect.size.x / 2;
                    let y = rect.size.y / 2;
                    let (x, y) = if let Some(transform) = rect.transform {
                        let [x, y] = transform.map([x.into(), y.into()]);
                        (x.round() as i32, y.round() as i32)
                    } else {
                        (rect.pos.x + x, rect.pos.y + y)
                    };
                    assert_eq!(GetPixel(dc, x, y), color(rect.rgb));
                    assert_ne!(IsWindowVisible(hwnd), 0);
                }
                ReleaseDC(hwnd, dst);
            }
            std::thread::sleep(Duration::from_millis(16).saturating_sub(now.elapsed()));
        }
        SelectObject(dc, initial_font);
        DeleteObject(font);
        #[cfg(test)]
        if smoke {
            assert_eq!(IsWindow(hwnd), 0);
            if !root_menu.is_null() {
                assert_eq!(IsMenu(root_menu), 0);
            }
        }
        SelectObject(dc, original);
        DeleteObject(bitmap);
        DeleteDC(dc);
        Ok(())
    }
}
#[test]
fn marker_hit_testing() {
    let rail = PreviewTimeline {
        position: 0,
        destinations: vec![(3, 500), (2, 500), (4, 505), (1, 0), (5, 1000)],
    };
    let at = |x| scrub(x, Some(&rail));
    assert_eq!(at(450), Input::InspectDestination(2));
    assert_eq!(at(454), Input::InspectDestination(4));
    assert_eq!(at(14), Input::SeekPermille(0));
    assert_eq!(at(886), Input::SeekPermille(1000));
    assert_eq!(at(445), Input::SeekPermille(494));
    assert_eq!(scrub(450, None), Input::SeekPermille(500));
}

#[test]
fn toolbar_window() {
    let mut batches = Vec::new();
    let mut preview = false;
    let mut selected = 0;
    workspace_loop(
        "Toolbar",
        &[],
        |events, _| {
            batches.push(events.to_vec());
            if events.contains(&Input::Key(32)) {
                preview = !preview;
            }
            if events.contains(&Input::Key(9)) {
                selected += 1;
            }
            let mut actions = [Input::Key(73); 10];
            actions[1] = Input::ShiftKey(39);
            let mut bar = CommandBar {
                keyframes: (!preview).then(|| Keyframes {
                    layer: selected,
                    id: format!("obj{selected}"),
                    period: 4800,
                    weights: vec![1, 1, 1, 1],
                    active: 0,
                }),
                layers: (!preview).then(|| LayerPage {
                    rows: vec![LayerRow {
                        index: selected,
                        id: format!("obj{selected}"),
                        depth: 1,
                        selected: true,
                    }],
                    page: 0,
                    count: 2,
                    previous: None,
                    next: Some(7),
                }),
                properties: (!preview).then(|| Properties {
                    index: selected,
                    id: format!("obj{selected}"),
                    parent: None,
                    shape: "Ellipse",
                    color: 0x86fff0,
                    position: Point::default(),
                    size: Point { x: 40, y: 40 },
                    actions,
                }),
                hint: "Select a layer",
                mode: if preview { "Preview" } else { "Design" },
                buttons: [("Test", Input::Key(49)); 8],
            };
            bar.buttons[0] = ("Play", Input::Key(32));
            bar.buttons[2] = ("Ellipse", Input::Key(50));
            (
                Frame {
                    dirty: false,
                    active_point: None,
                    path: None,
                    background: 0,
                    figures: vec![],
                    selected: None,
                    status: String::new(),
                },
                preview.then_some(PreviewTimeline::default()),
                Some(bar),
            )
        },
        WindowMode::Toolbar,
        &mut None,
        toolbar::SIZE,
    )
    .unwrap();
    assert_eq!(batches[1], [Input::Key(32)]);
    for n in [0, 2, 5, 6, 8] {
        assert!(batches[n].is_empty(), "{n} {:?}", batches[n]);
    }
    assert_eq!(batches[3], [Input::Down(Point { x: 70, y: 0 }), Input::Up]);
    assert_eq!(
        batches[4],
        [Input::SeekPermille(500), Input::SeekPermille(500)]
    );
    assert_eq!(batches[7], [Input::Key(32)]);
    assert_eq!(batches[9], [Input::Key(49)]);
    assert_eq!(batches[10], [Input::Key(50)]);
    assert_eq!(batches[11], [Input::Key(16)]);
    assert_eq!(batches[12], [Input::Key(50)]);
    let a = Point { x: 450, y: 100 };
    let b = Point { x: 480, y: 125 };
    assert_eq!(batches[13], [Input::Down(a), Input::Drag(b), Input::Up]);
    assert_eq!(
        batches[14],
        [Input::Target(a), Input::TargetDrag(b), Input::Up]
    );
    assert_eq!(batches[15], [Input::Key(32)]);
    assert!(batches[16].is_empty());
    assert_eq!(batches[17], [Input::Key(32)]);
    assert_eq!(batches[18], [Input::ShiftKey(39)]);
    assert_eq!(batches[19], [Input::Key(9)]);
    assert!(batches[20].is_empty());
    assert_eq!(batches[21], [Input::Key(73)]);
    assert_eq!(batches[22], [Input::SelectLayer(1)]);
    assert_eq!(batches[23], [Input::SelectLayer(7)]);
    assert!(batches[24].is_empty());
    assert_eq!(batches[25], [Input::Key(9)]);
    assert!(batches[26].is_empty());
    assert_eq!(
        batches[27],
        [Input::TimeMarker {
            index: 0,
            position: None
        }]
    );
    assert_eq!(
        batches[28],
        [Input::TimeMarker {
            index: 0,
            position: Some(375)
        }]
    );
    assert!(batches[29].is_empty());
    assert_eq!(batches[30], [Input::Key(9)]);
    assert!(batches[31].is_empty() && batches[32].is_empty());
}

#[test]
fn scrub_window() {
    let mut batches = Vec::new();
    timeline_loop(
        "Timeline",
        &[],
        |events, _| {
            batches.push(events.to_vec());
            (
                Frame {
                    dirty: false,
                    active_point: None,
                    path: None,
                    background: 0,
                    figures: vec![],
                    selected: None,
                    status: String::new(),
                },
                Some(PreviewTimeline {
                    position: 500,
                    destinations: vec![(2, 500)],
                }),
            )
        },
        WindowMode::Scrub,
        &mut None,
    )
    .unwrap();
    assert!(batches[0].is_empty());
    assert_eq!(batches[1], [Input::InspectDestination(2)]);
    assert_eq!(batches[2], [Input::SeekPermille(1000)]);
    assert_eq!(batches[3], [Input::SeekPermille(0)]);
    assert_eq!(
        batches[4],
        [
            Input::Down(Point { x: 70, y: 40 }),
            Input::Drag(Point {
                x: 200,
                y: RAIL_TOP
            }),
            Input::Up
        ]
    );
}

#[test]
fn hidden_window() {
    smoke_window(&mut None)
}
#[cfg(test)]
fn smoke_window(renderer: &mut Option<Offscreen>) {
    let mut received = false;
    window_loop(
        "Vetorim test",
        &[],
        |inputs, ms| {
            if !received {
                assert_eq!(ms, 0);
            }
            received |= inputs.iter().any(|e| matches!(e, Input::Key(32)));
            Frame {
                dirty: false,
                active_point: None,
                path: None,
                background: 0,
                figures: vec![],
                selected: None,
                status: String::new(),
            }
        },
        WindowMode::Smoke,
        renderer,
    )
    .unwrap();
    assert!(received);
}
#[test]
fn pixels() {
    verify_pixels(&mut None);
}
#[test]
#[ignore = "requires a graphics adapter, run explicitly"]
fn gpu_window() {
    let mut renderer = Some(Offscreen::new().unwrap());
    verify_pixels(&mut renderer);
    assert!(renderer.is_some(), "GPU transfer fell back to GDI");
    smoke_window(&mut renderer);
    assert!(renderer.is_some(), "Hidden window fell back to GDI");
    // Inject a geometry failure after a successful GPU frame, outside normal scene validation.
    unsafe {
        let screen = GetDC(null_mut());
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, WIDTH, HEIGHT + BAR);
        ReleaseDC(null_mut(), screen);
        let old = SelectObject(dc, bitmap);
        let frame = Frame {
            dirty: false,
            active_point: None,
            path: None,
            background: 0x789123,
            figures: vec![
                Figure {
                    gradient: None,
                    transform: None,
                    alpha: 255,
                    shape: Shape::Rect,
                    pos: Point { x: 40, y: 40 },
                    size: Point { x: 20, y: 20 },
                    rgb: 0x2468ac,
                },
                Figure {
                    gradient: None,
                    transform: None,
                    alpha: 255,
                    shape: Shape::Ellipse,
                    pos: Point { x: 200, y: 200 },
                    size: Point { x: 0, y: 5 },
                    rgb: 0,
                },
            ],
            selected: None,
            status: String::new(),
        };
        paint(dc, &frame, &mut renderer);
        assert!(renderer.is_none());
        assert_eq!(GetPixel(dc, 5, 5), color(0x789123));
        assert_eq!(GetPixel(dc, 50, 50), color(0x2468ac));
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
    }
}
#[cfg(test)]
fn verify_pixels(renderer: &mut Option<Offscreen>) {
    unsafe {
        let screen = GetDC(null_mut());
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, WIDTH, HEIGHT + BAR);
        ReleaseDC(null_mut(), screen);
        let old = SelectObject(dc, bitmap);
        assert!(!transfer(dc, &[1, 2, 3]));
        let empty = Frame {
            dirty: false,
            active_point: None,
            path: None,
            background: 0x123456,
            figures: vec![],
            selected: None,
            status: String::new(),
        };
        let rail = PreviewTimeline {
            position: 500,
            destinations: vec![(0, 250), (1, 500)],
        };
        paint_frame(dc, &empty, renderer, Some(&rail));
        assert_eq!(GetPixel(dc, marker_x(250), RAIL_TOP + 8), color(0xe7adff));
        assert_eq!(GetPixel(dc, 450, HEIGHT - 1), color(0x123456));
        assert_eq!(GetPixel(dc, WIDTH - 1, HEIGHT - 1), color(0x123456));
        assert_eq!(GetPixel(dc, WIDTH - 1, HEIGHT + BAR - 1), color(0x101624));
        assert_eq!(GetPixel(dc, 450, RAIL_TOP + 8), color(0xffcf43));
        assert_eq!(GetPixel(dc, 450, RAIL_TOP), color(0xe7adff));
        assert_eq!(GetPixel(dc, 200, RAIL_TOP + 8), color(0x50ffdb));
        assert_eq!(GetPixel(dc, 700, RAIL_TOP + 8), color(0x526681));
        paint(dc, &empty, renderer);
        assert_eq!(GetPixel(dc, 450, RAIL_TOP + 8), color(0x101624));
        paint(
            dc,
            &Frame {
                dirty: false,
                active_point: Some(Point { x: 90, y: 100 }),
                path: Some(vec![
                    Point { x: 40, y: 100 },
                    Point { x: 90, y: 100 },
                    Point { x: 180, y: 100 },
                ]),
                background: 0,
                figures: vec![],
                selected: None,
                status: String::new(),
            },
            renderer,
        );
        assert_eq!(GetPixel(dc, 180, 100), color(0x50ffdb));
        assert_eq!(GetPixel(dc, 90, 100), color(0xffcf43));
        paint(
            dc,
            &Frame {
                dirty: false,
                active_point: None,
                path: None,
                background: 0,
                figures: vec![],
                selected: None,
                status: String::new(),
            },
            renderer,
        );
        assert_eq!(GetPixel(dc, 180, 100), color(0));
        assert_eq!(GetPixel(dc, 90, 100), color(0));
        for shape in [
            Shape::Triangle,
            Shape::Ellipse,
            Shape::Rect,
            Shape::Diamond,
            Shape::Star,
        ] {
            paint(
                dc,
                &Frame {
                    dirty: false,
                    active_point: None,
                    path: None,
                    background: 0x112233,
                    figures: vec![Figure {
                        gradient: None,
                        transform: None,
                        alpha: 255,
                        pos: Point { x: 20, y: 20 },
                        size: Point { x: 100, y: 100 },
                        shape: shape.clone(),
                        rgb: 0x55ffee,
                    }],
                    selected: None,
                    status: String::new(),
                },
                renderer,
            );
            assert_eq!(GetPixel(dc, 70, 70), color(0x55ffee));
            assert_eq!(GetPixel(dc, 5, 5), color(0x112233));
            if matches!(shape, Shape::Diamond | Shape::Star) {
                assert_eq!(GetPixel(dc, 30, 30), color(0x112233));
                assert_eq!(
                    GetPixel(dc, 70, 110),
                    color(if shape == Shape::Star {
                        0x112233
                    } else {
                        0x55ffee
                    })
                );
            }
            assert_eq!(GetPixel(dc, 70, HEIGHT - 70), color(0x112233));
        }
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
    }
}

#[test]
fn native_menu_dispatch() {
    const MENUS: Menus = &[
        ("Edit", &[("Undo", Input::Undo)]),
        ("Motion", &[("Pause", Input::ShiftKey(54))]),
        (
            "Playback",
            &[
                ("Preview", Input::Key(32)),
                ("Pause", Input::Key(70)),
                ("Step", Input::Key(78)),
                ("Inspect", Input::Key(66)),
                ("Restart", Input::Key(82)),
            ],
        ),
    ];
    assert_eq!(command(MENUS, 2), Some(Input::ShiftKey(54)));
    assert_eq!(command(MENUS, 0), None);
    assert_eq!(command(MENUS, 8), None);
    let mut received = vec![];
    window_loop(
        "Vetorim menu test",
        MENUS,
        |inputs, ms| {
            if inputs.contains(&Input::Undo) {
                assert_eq!(ms, 0);
            }
            received.extend_from_slice(inputs);
            Frame {
                dirty: false,
                active_point: None,
                path: None,
                background: 0,
                figures: vec![],
                selected: None,
                status: String::new(),
            }
        },
        WindowMode::Smoke,
        &mut None,
    )
    .unwrap();
    let mut expected = vec![Input::Key(32), Input::Undo];
    expected.extend([32, 78, 70, 66, 78, 82, 66, 32, 82, 70].map(Input::Key));
    assert_eq!(received, expected);
}

#[test]
fn menu_exit_discards_only_the_blocked_interval() {
    let mut clock = FrameClock::new(Instant::now());
    let exit = clock.last + Duration::from_secs(5);
    RESET_CLOCK.set(true);
    assert_eq!(elapsed_ms(&mut clock, exit, false), 0);
    assert_eq!(
        elapsed_ms(&mut clock, exit + Duration::from_millis(16), false),
        16
    );
}
