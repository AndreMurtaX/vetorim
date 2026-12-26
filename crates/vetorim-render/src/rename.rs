//! Native Windows layer ID and vector text editor. Validation and history belong to Studio.
use std::cell::Cell;
use windows_sys::Win32::{
    Foundation::*, System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*,
};

const FIELD: i32 = 101;
// One extra code unit makes an overlong name distinguishable from a valid one.
thread_local! { static ANSWER: Cell<[u16; 66]> = const { Cell::new([0;66]) }; }

fn template(initial: &str, lettering: bool) -> Vec<u32> {
    let controls = [
        (
            0x82,
            100,
            0,
            [8, 7, 244, 12],
            if lettering {
                "Text (1-48): A-Z 0-9 space . , ! ? : + - /"
            } else {
                "Layer ID (1-64 letters A-Z, digits or underscores)"
            },
        ),
        (
            0x81,
            FIELD,
            WS_BORDER | WS_TABSTOP | (ES_AUTOHSCROLL | ES_MULTILINE) as u32,
            [8, 22, 244, 16],
            initial,
        ),
        (
            0x80,
            IDOK,
            WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
            [142, 51, 52, 16],
            if lettering { "Apply" } else { "Rename" },
        ),
        (0x80, IDCANCEL, WS_TABSTOP, [200, 51, 52, 16], "Cancel"),
    ];
    dialog_template(
        if lettering {
            "Vector text"
        } else {
            "Rename layer"
        },
        "Segoe UI",
        [260, 78],
        controls,
    )
}

type Control<'a> = (u16, i32, u32, [u16; 4], &'a str);

pub(super) fn dialog_template<const N: usize>(
    title: &str,
    font: &str,
    size: [u16; 2],
    controls: [Control<'_>; N],
) -> Vec<u32> {
    // Standard DLGTEMPLATE followed by DWORD-aligned DLGITEMTEMPLATE records.
    let style =
        WS_POPUP | WS_CAPTION | WS_SYSMENU | (DS_MODALFRAME | DS_CENTER | DS_SETFONT) as u32;
    let mut words = vec![
        style as u16,
        (style >> 16) as u16,
        0,
        0,
        N as u16,
        0,
        0,
        size[0],
        size[1],
        0,
        0,
    ];
    words.extend(title.encode_utf16().chain([0, 9]));
    words.extend(font.encode_utf16().chain([0]));
    for (class, id, flags, bounds, text) in controls {
        if words.len() % 2 != 0 {
            words.push(0);
        }
        let style = flags | WS_VISIBLE | WS_CHILD;
        words.extend([style as u16, (style >> 16) as u16, 0, 0]);
        words.extend(bounds);
        words.extend([id as u16, 0xffff, class]);
        words.extend(text.encode_utf16().chain([0, 0]));
    }
    words.push(0);
    words
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u32::from(pair[0]) | (u32::from(pair[1]) << 16))
        .collect()
}

#[cfg(test)]
thread_local! { static RESPONSE: Cell<Option<(i32, &'static str)>> = const { Cell::new(None) }; }

unsafe extern "system" fn dialog(hwnd: HWND, msg: u32, w: WPARAM, _: LPARAM) -> isize {
    // SAFETY: The modal dialog owns the controls. No pointers escape the calls.
    unsafe {
        if msg == WM_INITDIALOG {
            #[cfg(test)]
            if let Some((button, text)) = RESPONSE.take() {
                let mut initial = [0; 66];
                let n = GetDlgItemTextW(hwnd, FIELD, initial.as_mut_ptr(), 66);
                let next: Vec<_> = text.encode_utf16().chain([0]).collect();
                if n != 4
                    || initial[..4] != [98, 97, 108, 108]
                    || SetDlgItemTextW(hwnd, FIELD, next.as_ptr()) == 0
                {
                    EndDialog(hwnd, -1);
                } else {
                    SendMessageW(hwnd, WM_COMMAND, button as usize, 0);
                }
            }
            return 1;
        }
        if msg == WM_CLOSE || (msg == WM_COMMAND && w == IDCANCEL as usize) {
            EndDialog(hwnd, IDCANCEL as isize);
            return 1;
        }
        if msg == WM_COMMAND && w == IDOK as usize {
            let mut answer = [0; 66];
            GetDlgItemTextW(hwnd, FIELD, answer.as_mut_ptr(), 66);
            ANSWER.set(answer);
            EndDialog(hwnd, IDOK as isize);
            return 1;
        }
    }
    0
}

fn show(owner: HWND, initial: &str, lettering: bool) -> Result<Option<String>, String> {
    if initial.len() > 64 || !initial.is_ascii() || initial.contains('\0') {
        return Err("Invalid current layer ID".into());
    }
    let data = template(initial, lettering);
    ANSWER.set([0; 66]);
    // SAFETY: data is DWORD aligned and lives until the synchronous dialog returns.
    let code = unsafe {
        DialogBoxIndirectParamW(
            GetModuleHandleW(std::ptr::null()),
            data.as_ptr().cast(),
            owner,
            Some(dialog),
            0,
        )
    };
    if code == IDCANCEL as isize {
        return Ok(None);
    }
    if code != IDOK as isize {
        return Err("Cannot open layer editor".into());
    }
    let answer = ANSWER.replace([0; 66]);
    let n = answer.iter().position(|&c| c == 0).unwrap_or(answer.len());
    if lettering && n > 48 {
        return Err("Text exceeds 48 characters".into());
    }
    if n > 64 {
        return Err("Layer ID exceeds 64 characters".into());
    }
    String::from_utf16(&answer[..n])
        .map(Some)
        .map_err(|_| "Invalid layer input".into())
}

pub(super) fn choose(owner: HWND, initial: &str) -> Result<Option<String>, String> {
    if owner.is_null() {
        return Err("Activate Studio before renaming a layer".into());
    }
    show(owner, initial, false)
}

pub(super) fn lettering(owner: HWND, initial: &str) -> Result<Option<String>, String> {
    if owner.is_null() {
        return Err("Activate Studio before editing text".into());
    }
    show(owner, initial, true)
}
#[test]
fn native_lettering_dialog() {
    let run = |button, text| {
        RESPONSE.set(Some((button, text)));
        show(std::ptr::null_mut(), "ball", true)
    };
    assert_eq!(
        run(IDOK, " GO  NOW! ").unwrap().as_deref(),
        Some(" GO  NOW! ")
    );
    assert_eq!(run(IDCANCEL, "NO").unwrap(), None);
    assert_eq!(
        run(IDOK, "123456789012345678901234567890123456789012345678")
            .unwrap()
            .unwrap()
            .len(),
        48
    );
    assert!(run(IDOK, "1234567890123456789012345678901234567890123456789").is_err());
}
#[test]
fn native_rename_dialog() {
    let run = |button, text| {
        RESPONSE.set(Some((button, text)));
        show(std::ptr::null_mut(), "ball", false)
    };
    assert_eq!(run(IDOK, "Moon_2").unwrap().as_deref(), Some("Moon_2"));
    assert_eq!(run(IDCANCEL, "discarded").unwrap(), None);
    assert!(
        run(
            IDOK,
            "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789abc"
        )
        .is_err()
    );
    assert_eq!(
        run(
            IDOK,
            "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789ab"
        )
        .unwrap()
        .unwrap()
        .len(),
        64
    );
    assert!(
        run(IDOK, "first\r\nsecond")
            .unwrap()
            .unwrap()
            .contains('\n')
    );
}
