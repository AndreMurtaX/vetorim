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
                VK_SHIFT,
            },
            WindowsAndMessaging::*,
        },
    },
    core::w,
};
// WM_CLOSE can also arrive synchronously through WM_SYSCOMMAND.
thread_local! {static CLOSING:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};}
// Menu tracking blocks DispatchMessageW. Do not apply its elapsed time to
// the first frame after a selection or cancellation.
thread_local! {static MENU_EXIT:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};}
fn elapsed_ms(last: &mut Instant, now: Instant) -> u64 {
    if MENU_EXIT.replace(false) {
        *last = now;
        return 0;
    }
    let ms = (now - *last).as_millis() as u64;
    *last += Duration::from_millis(ms);
    ms
}
const BAR: i32 = 42;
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
fn file_with(
    open: bool,
    extension: &str,
    show: impl FnOnce(&mut OPENFILENAMEW) -> Result<bool, String>,
) -> Result<Option<std::path::PathBuf>, String> {
    use std::os::windows::ffi::OsStringExt;
    let filter: Vec<u16> = format!("Vetorim (*.{extension})\0*.{extension}\0\0")
        .encode_utf16()
        .collect();
    let mut buffer = vec![0u16; 32768];
    let mut params = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: filter.as_ptr(),
        nFilterIndex: 1,
        lpstrTitle: if open {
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
            MENU_EXIT.set(true);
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
    let path = r"C:\Art work\Moon 🌙";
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
            MENU_EXIT.set(true);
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
unsafe extern "system" fn window(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        // Native menu selection can arrive synchronously inside DispatchMessageW.
        if msg == WM_COMMAND && l == 0 && w <= u16::MAX as usize {
            PostMessageW(hwnd, MENU_EVENT, w, 0);
            return 0;
        }
        if msg == WM_EXITMENULOOP {
            MENU_EXIT.set(true);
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
unsafe fn paint(dc: HDC, f: &Frame, renderer: &mut Option<Offscreen>) {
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
        if renderer.is_none() {
            SetDCBrushColor(dc, color(f.background));
            Rectangle(dc, 0, 0, WIDTH, HEIGHT);
            for fig in &f.figures {
                let p = fig.pos;
                let q = p.offset(fig.size);
                SetDCBrushColor(dc, color(fig.rgb));
                match fig.shape {
                    Shape::Ellipse => {
                        Ellipse(dc, p.x, p.y, q.x, q.y);
                    }
                    Shape::Rect => {
                        Rectangle(dc, p.x, p.y, q.x, q.y);
                    }
                    Shape::Diamond | Shape::Star => {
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
            let p = s.pos;
            let q = p.offset(s.size);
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
                let count = ((b.x - a.x).abs().max((b.y - a.y).abs()) / 10).max(1);
                for i in 1..count {
                    let x = a.x + (b.x - a.x) * i / count;
                    let y = a.y + (b.y - a.y) * i / count;
                    Ellipse(dc, x - 2, y - 2, x + 3, y + 3);
                }
                Ellipse(dc, b.x - 7, b.y - 7, b.x + 8, b.y + 8);
            }
            if let Some(p) = f.active_point {
                SetDCBrushColor(dc, color(0xffcf43));
                Ellipse(dc, p.x - 9, p.y - 9, p.x + 10, p.y + 10);
            }
            SelectObject(dc, previous);
        }
        SetDCBrushColor(dc, color(0x101624));
        Rectangle(dc, 0, HEIGHT, WIDTH, HEIGHT + BAR);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, color(0xc8f7ea));
        let text: Vec<u16> = f.status.encode_utf16().collect();
        TextOutW(dc, 14, HEIGHT + 11, text.as_ptr(), text.len() as i32);
        SelectObject(dc, pen);
        SelectObject(dc, old);
    }
}
pub fn run_with_menus(
    title: &str,
    menus: Menus,
    update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    let mut renderer = if std::env::var("VETORIM_RENDERER").as_deref() == Ok("gdi") {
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
    };
    window_loop(title, menus, update, false, &mut renderer)
}
fn key_input(code: usize, control: bool, shift: bool, repeated: bool) -> Option<Input> {
    use vetorim_core::Arrow::*;
    if repeated {
        return None;
    }
    Some(match (control, code) {
        (true, 66) if !shift => Input::Capture,
        (true, 78) if !shift => Input::New,
        (true, 79) if !shift => Input::Open,
        (true, 66 | 78 | 79) => return None,
        (true, 90) => Input::Undo,
        (true, 89) => Input::Redo,
        (true, 37..=40) if !shift => Input::Resize([Left, Up, Right, Down][code - 37]),
        (true, 37..=40 | 77 | 81 | 86 | 88) => return None,
        (false, key @ (9 | 37..=40 | 52..=57 | 69 | 81 | 83)) if shift => {
            Input::ShiftKey(key as u32)
        }
        (false, 37..=40) => Input::Arrow([Left, Up, Right, Down][code - 37]),
        _ => Input::Key(code as u32),
    })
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
        assert_eq!(key_input(code, true, true, false), None);
        assert_eq!(
            key_input(code, false, true, false),
            Some(Input::ShiftKey(code as u32))
        );
    }
}

fn window_loop(
    title: &str,
    menus: Menus,
    mut update: impl FnMut(&[Input], u64) -> Frame,
    smoke: bool,
    renderer: &mut Option<Offscreen>,
) -> Result<(), String> {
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
            right: WIDTH,
            bottom: HEIGHT + BAR,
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
        let bitmap = CreateCompatibleBitmap(screen, WIDTH, HEIGHT + BAR);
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
            assert_eq!((client.right, client.bottom), (WIDTH, HEIGHT + BAR));
        }
        #[cfg(test)]
        if smoke {
            assert_eq!(IsWindowVisible(hwnd), 0);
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
        let mut last = Instant::now();
        #[cfg(test)]
        if smoke && !menus.is_empty() {
            last -= Duration::from_secs(5);
        }
        let mut inputs = Vec::new();
        let mut targeting = false;
        'frames: loop {
            inputs.clear();
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                let p = Point {
                    x: msg.lParam as i16 as i32,
                    y: (msg.lParam >> 16) as i16 as i32,
                };
                match msg.message {
                    MENU_EVENT if msg.hwnd == hwnd => {
                        if let Some(input) = command(menus, msg.wParam) {
                            inputs.push(input);
                        }
                    }
                    WM_QUIT => break 'frames,
                    WM_LBUTTONDOWN if p.y < HEIGHT => {
                        SetCapture(hwnd);
                        inputs.push(Input::Down(p))
                    }
                    WM_RBUTTONDOWN if p.y < HEIGHT => {
                        targeting = true;
                        SetCapture(hwnd);
                        inputs.push(Input::Target(p))
                    }
                    WM_MOUSEMOVE if targeting && msg.wParam & 2 != 0 => {
                        inputs.push(Input::TargetDrag(p))
                    }
                    WM_MOUSEMOVE if msg.wParam & 1 != 0 => inputs.push(Input::Drag(p)),
                    WM_LBUTTONUP | WM_RBUTTONUP => {
                        targeting = false;
                        ReleaseCapture();
                        inputs.push(Input::Up)
                    }
                    WM_KEYDOWN => inputs.extend(key_input(
                        msg.wParam,
                        GetKeyState(VK_CONTROL as i32) < 0,
                        GetKeyState(VK_SHIFT as i32) < 0,
                        msg.lParam & (1 << 30) != 0,
                    )),
                    _ => {}
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let now = Instant::now();
            let ms = elapsed_ms(&mut last, now);
            let frame = update(&inputs, ms);
            if CLOSING.replace(false)
                && (!frame.dirty
                    || MessageBoxW(
                        hwnd,
                        w!("Discard unsaved changes? Choose No to return and press S to save."),
                        w!("Vetorim Studio"),
                        MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
                    ) == IDYES)
            {
                DestroyWindow(hwnd);
                continue;
            }
            if smoke {
                SendMessageW(hwnd, WM_SYSCOMMAND, SC_CLOSE as usize, 0);
            }
            if IsIconic(hwnd) == 0 {
                paint(dc, &frame, renderer);
                let dst = GetDC(hwnd);
                BitBlt(dst, 0, 0, WIDTH, HEIGHT + BAR, dc, 0, 0, SRCCOPY);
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
fn hidden_window() {
    smoke_window(&mut None)
}
#[cfg(test)]
fn smoke_window(renderer: &mut Option<Offscreen>) {
    let mut received = false;
    window_loop(
        "Vetorim test",
        &[],
        |inputs, _| {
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
        true,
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
                    shape: Shape::Rect,
                    pos: Point { x: 40, y: 40 },
                    size: Point { x: 20, y: 20 },
                    rgb: 0x2468ac,
                },
                Figure {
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
                        pos: Point { x: 20, y: 20 },
                        size: Point { x: 100, y: 100 },
                        shape,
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
        true,
        &mut None,
    )
    .unwrap();
    let mut expected = vec![Input::Key(32), Input::Undo];
    expected.extend([32, 78, 70, 66, 78, 82, 66, 32, 82, 70].map(Input::Key));
    assert_eq!(received, expected);
}

#[test]
fn menu_exit_discards_only_the_blocked_interval() {
    let mut last = Instant::now();
    let exit = last + Duration::from_secs(5);
    MENU_EXIT.set(true);
    assert_eq!(elapsed_ms(&mut last, exit), 0);
    assert_eq!(elapsed_ms(&mut last, exit + Duration::from_millis(16)), 16);
}
