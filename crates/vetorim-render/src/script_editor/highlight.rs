//! Non-mutating syntax overlay on the native multiline EDIT control.
use super::*;
use std::ops::Range;
use windows_sys::Win32::{
    Graphics::Gdi::*,
    UI::{
        Controls::{
            EM_CHARFROMPOS, EM_GETFIRSTVISIBLELINE, EM_GETRECT, EM_GETSEL, EM_LINEINDEX,
            EM_POSFROMCHAR,
        },
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
    },
};
thread_local! {
    static ERROR:Cell<Option<usize>>=const{Cell::new(None)};
}
const KEYWORD: u32 = 0x98328a;
const TYPE: u32 = 0x975006;
const NUMBER: u32 = 0x2248aa;
const COMMENT: u32 = 0x316834;
const ALERT: u32 = 0x2222c8;

fn spans(text: &[u16], visible: Range<usize>, mut emit: impl FnMut(Range<usize>, u32)) {
    let mut i = 0;
    let ascii = |j: usize| {
        text.get(j)
            .copied()
            .and_then(|v| u8::try_from(v).ok())
            .unwrap_or(0)
    };
    while i < text.len().min(visible.end) {
        let start = i;
        let c = ascii(i);
        let color = if c == b'/' && matches!(ascii(i + 1), b'/' | b'*') {
            let block = ascii(i + 1) == b'*';
            i += 2;
            while i < text.len() {
                if !block && matches!(ascii(i), b'\r' | b'\n') {
                    break;
                }
                if block && ascii(i) == b'*' && ascii(i + 1) == b'/' {
                    i += 2;
                    break;
                }
                i += 1;
            }
            COMMENT
        } else if c.is_ascii_alphanumeric() || c == b'_' {
            i += 1;
            while ascii(i).is_ascii_alphanumeric() || ascii(i) == b'_' {
                i += 1;
            }
            if i <= visible.start {
                continue;
            }
            if c.is_ascii_digit() && text[start..i].iter().all(|&ch| (48..=57).contains(&ch)) {
                NUMBER
            } else if i - start <= 16 {
                match String::from_utf16_lossy(&text[start..i]).as_str() {
                    "public" | "private" | "class" | "extends" | "new" | "function" | "var"
                    | "const" | "if" | "else" | "return" | "this" | "true" | "false" => KEYWORD,
                    "int" | "Number" | "Array" | "void" | "Boolean" | "Sprite" | "MovieClip"
                    | "Button" | "MouseEvent" | "Keyboard" => TYPE,
                    _ => continue,
                }
            } else {
                continue;
            }
        } else {
            i += 1;
            continue;
        };
        if i > visible.start {
            emit(start.max(visible.start)..i.min(visible.end), color);
        }
    }
}

pub(super) unsafe fn attach(field: HWND) {
    ERROR.set(None);
    // No text or callback state is retained by the subclass.
    unsafe {
        SetWindowSubclass(field, Some(editor), 1, 0);
    }
}
pub(super) unsafe fn diagnostic(field: HWND, at: Option<usize>) {
    ERROR.set(at);
    unsafe {
        InvalidateRect(field, std::ptr::null(), 0);
    }
}
unsafe extern "system" fn editor(
    field: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    unsafe {
        if msg == WM_NCDESTROY {
            RemoveWindowSubclass(field, Some(editor), 1);
            ERROR.set(None);
        }
        let result = DefSubclassProc(field, msg, w, l);
        if msg == WM_PAINT && IsWindow(field) != 0 {
            let dc = GetDC(field);
            if !dc.is_null() {
                let _ = std::panic::catch_unwind(|| overlay(field, dc));
                ReleaseDC(field, dc);
            }
        }
        if matches!(
            msg,
            WM_KEYUP
                | WM_LBUTTONUP
                | WM_HSCROLL
                | WM_VSCROLL
                | WM_MOUSEWHEEL
                | WM_SETFOCUS
                | WM_KILLFOCUS
        ) {
            InvalidateRect(field, std::ptr::null(), 0);
        }
        result
    }
}
unsafe fn overlay(field: HWND, dc: HDC) {
    unsafe {
        let len = GetWindowTextLengthW(field) as usize;
        if len > 131072 {
            return;
        }
        let mut text = vec![0; len + 1];
        if GetWindowTextW(field, text.as_mut_ptr(), (len + 1) as i32) as usize != len {
            return;
        }
        text.truncate(len);
        let (mut a, mut b) = (0u32, 0u32);
        SendMessageW(
            field,
            EM_GETSEL,
            (&mut a as *mut u32) as usize,
            (&mut b as *mut u32) as isize,
        );
        let mut r = RECT::default();
        SendMessageW(field, EM_GETRECT, 0, (&mut r as *mut RECT) as isize);
        let saved = SaveDC(dc);
        if saved == 0 {
            return;
        }
        SelectObject(dc, SendMessageW(field, WM_GETFONT, 0, 0) as HGDIOBJ);
        IntersectClipRect(dc, r.left, r.top, r.right, r.bottom);
        let mut metrics = TEXTMETRICW::default();
        GetTextMetricsW(dc, &mut metrics);
        let h = metrics.tmHeight.max(1);
        let first = SendMessageW(field, EM_GETFIRSTVISIBLELINE, 0, 0) as usize;
        let line = |i| (SendMessageW(field, EM_LINEINDEX, i, 0) as usize).min(len);
        let range = line(first)..line(first + ((r.bottom - r.top).max(0) / h + 2) as usize);
        let position = |i| {
            let packed = SendMessageW(field, EM_POSFROMCHAR, i, 0);
            (packed != -1).then_some((packed as i16 as i32, (packed >> 16) as i16 as i32))
        };
        // EM_POSFROMCHAR packs X into a signed word. Resolve each viewport
        // edge to a character first, so a distant token cannot wrap into view.
        let mut visible = Vec::new();
        let rows = (r.bottom - r.top).max(0).div_euclid(h) + 2;
        for row in first..first + rows as usize {
            let start = line(row);
            let end = line(row + 1);
            if start >= end || end - start > u16::MAX as usize {
                continue;
            }
            let y = r.top + (row - first) as i32 * h;
            if y >= r.bottom || y + h <= r.top {
                continue;
            }
            let edge = |x: i32| {
                let pixel = ((y.max(r.top) as u32) << 16) | (x as u16 as u32);
                let result = SendMessageW(field, EM_CHARFROMPOS, 0, pixel as isize);
                // The low word is the document offset modulo 65536.
                let index = start + (result as u16).wrapping_sub(start as u16) as usize;
                (result != -1 && ((result >> 16) as u16) == row as u16 && index <= end)
                    .then_some(index)
            };
            if let (Some(left), Some(right)) = (edge(r.left), edge(r.right - 1)) {
                visible.push(left.saturating_sub(1).max(start)..(right + 1).min(end));
            }
        }
        SetBkMode(dc, TRANSPARENT as i32);
        spans(&text, range.clone(), |run, rgb| {
            SetTextColor(dc, rgb);
            for window in &visible {
                let mut i = run.start.max(window.start);
                let stop = run.end.min(window.end);
                while i < stop {
                    if !(32..=126).contains(&text[i]) || (a..b).contains(&(i as u32)) {
                        i += 1;
                        continue;
                    }
                    let start = i;
                    while i < stop && (32..=126).contains(&text[i]) && !(a..b).contains(&(i as u32))
                    {
                        i += 1;
                    }
                    if let Some((x, y)) = position(start) {
                        TextOutW(dc, x, y, text[start..i].as_ptr(), (i - start) as i32);
                    }
                }
            }
        });
        if let Some(at) = ERROR.get()
            && at >= range.start
            && at <= range.end
            && (at == len || visible.iter().any(|window| window.contains(&at)))
        {
            let mut point = if at == len { None } else { position(at) };
            if at == len {
                let mut caret = POINT::default();
                if GetCaretPos(&mut caret) != 0 && a as usize == at {
                    point = Some((caret.x, caret.y));
                }
            }
            if let Some((x, y)) = point {
                SetDCBrushColor(dc, ALERT);
                FillRect(
                    dc,
                    &RECT {
                        left: x,
                        top: y + h - 2,
                        right: x + metrics.tmAveCharWidth.max(6),
                        bottom: y + h,
                    },
                    GetStockObject(DC_BRUSH),
                );
            }
        }
        RestoreDC(dc, saved);
    }
}

#[test]
fn syntax_ranges() {
    let script =
        "/* 🎨 class\r\nprivate */ public var x1:int = -24; // 123\r\nif (true) return; /* open";
    let data = script.encode_utf16().collect::<Vec<_>>();
    let tokens = |range| {
        let mut items = Vec::new();
        spans(&data, range, |run, color| {
            items.push((String::from_utf16_lossy(&data[run]), color))
        });
        items
    };
    let rows = tokens(0..data.len());
    assert_eq!(
        rows.iter()
            .map(|(s, c)| (s.as_str(), *c))
            .collect::<Vec<_>>(),
        [
            ("/* 🎨 class\r\nprivate */", COMMENT),
            ("public", KEYWORD),
            ("var", KEYWORD),
            ("int", TYPE),
            ("24", NUMBER),
            ("// 123", COMMENT),
            ("if", KEYWORD),
            ("true", KEYWORD),
            ("return", KEYWORD),
            ("/* open", COMMENT)
        ]
    );
    let offset = "/* 🎨 class\r\n".encode_utf16().count();
    assert_eq!(
        tokens(offset..offset + 7),
        [("private".to_owned(), COMMENT)]
    );
}

#[test]
fn native_syntax_colors() {
    use std::ptr::null_mut;
    use windows_sys::Win32::UI::Controls::{EM_CANUNDO, EM_REPLACESEL, EM_UNDO};
    use windows_sys::core::w;
    unsafe {
        let field = CreateWindowExW(
            0,
            w!("EDIT"),
            w!("public var x:int = 123; // hello"),
            WS_POPUP | ES_MULTILINE as u32 | ES_AUTOHSCROLL as u32,
            0,
            0,
            600,
            140,
            null_mut(),
            null_mut(),
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null(),
        );
        assert!(!field.is_null());
        SendMessageW(
            field,
            WM_SETFONT,
            GetStockObject(ANSI_FIXED_FONT) as usize,
            0,
        );
        attach(field);
        let screen = GetDC(field);
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, 600, 140);
        ReleaseDC(field, screen);
        let old = SelectObject(dc, bitmap);
        let colors = || {
            PatBlt(dc, 0, 0, 600, 140, WHITENESS);
            overlay(field, dc);
            let mut counts = [0usize; 5];
            for y in 0..42 {
                for x in 0..600 {
                    let pixel = GetPixel(dc, x, y);
                    for (i, color) in [KEYWORD, TYPE, NUMBER, COMMENT, ALERT].iter().enumerate() {
                        if pixel == *color {
                            counts[i] += 1;
                        }
                    }
                }
            }
            counts
        };
        SendMessageW(field, EM_SETSEL, 0, 0);
        diagnostic(field, Some(11));
        let full = colors();
        SendMessageW(field, EM_SETSEL, 0, 10);
        let selection = colors();
        let unchanged = SendMessageW(field, EM_GETSEL, 0, 0);
        diagnostic(field, None);
        let cleared = colors();
        // Compare replacement undo to the same native EDIT without the overlay.
        let plain = CreateWindowExW(
            0,
            w!("EDIT"),
            w!("public var x:int = 123; // hello"),
            WS_POPUP | ES_MULTILINE as u32 | ES_AUTOHSCROLL as u32,
            0,
            0,
            600,
            140,
            null_mut(),
            null_mut(),
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null(),
        );
        assert!(!plain.is_null());
        SendMessageW(plain, EM_SETSEL, 0, 10);
        for h in [plain, field] {
            SendMessageW(h, EM_REPLACESEL, 1, w!("private var") as isize);
        }
        overlay(field, dc);
        let undo = SendMessageW(field, EM_CANUNDO, 0, 0);
        SendMessageW(field, EM_UNDO, 0, 0);
        SendMessageW(plain, EM_UNDO, 0, 0);
        let read = |hwnd| {
            let mut text = [0; 128];
            let len = GetWindowTextW(hwnd, text.as_mut_ptr(), 128);
            String::from_utf16_lossy(&text[..len as usize])
        };
        let pair = (read(plain), read(field));
        DestroyWindow(plain);
        SetWindowTextW(field, w!("public var x:int = 123; // hello"));
        SendMessageW(field, EM_SETSEL, 0, 0);
        SendMessageW(field, EM_REPLACESEL, 1, w!("// ") as isize);
        overlay(field, dc);
        SendMessageW(field, EM_UNDO, 0, 0);
        let mut restored = [0u16; 128];
        let len = GetWindowTextW(field, restored.as_mut_ptr(), 128);
        // Position an offscreen token one full signed-coordinate cycle away.
        let mut measured = TEXTMETRICW::default();
        let previous = SelectObject(dc, GetStockObject(ANSI_FIXED_FONT));
        GetTextMetricsW(dc, &mut measured);
        SelectObject(dc, previous);
        let count = 65536usize.div_ceil(measured.tmAveCharWidth.max(1) as usize);
        let long: Vec<u16> = format!("{}public", " ".repeat(count))
            .encode_utf16()
            .chain([0])
            .collect();
        SetWindowTextW(field, long.as_ptr());
        SendMessageW(field, EM_SETSEL, 0, 0);
        assert_eq!(GetWindowTextLengthW(field) as usize, count + 6);
        diagnostic(field, Some(count));
        let wrapped = colors();
        let scrolled: Vec<_> = format!("{}public", " ".repeat(160))
            .encode_utf16()
            .chain([0])
            .collect();
        SetWindowTextW(field, scrolled.as_ptr());
        SendMessageW(field, EM_SETSEL, 166, 166);
        SendMessageW(
            field,
            windows_sys::Win32::UI::Controls::EM_LINESCROLL,
            130,
            0,
        );
        diagnostic(field, Some(160));
        let revealed = colors();
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        DestroyWindow(field);
        assert_eq!(wrapped, [0; 5]);
        assert!(revealed[0] > 0 && revealed[4] > 0, "{revealed:?}");
        assert!(full.iter().all(|&n| n > 0), "{full:?}");
        assert_eq!(selection[0], 0);
        assert_eq!(unchanged, 10 << 16);
        assert_eq!(cleared[4], 0);
        assert_eq!(pair.0, pair.1);
        assert_ne!(undo, 0);
        assert_eq!(
            String::from_utf16_lossy(&restored[..len as usize]),
            "public var x:int = 123; // hello"
        );
    }
}
