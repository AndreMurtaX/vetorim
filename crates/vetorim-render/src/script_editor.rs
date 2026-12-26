//! Modal Windows text editing. Studio owns validation, file creation and history.
mod highlight;
use std::cell::Cell;
use windows_sys::Win32::{
    Foundation::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Controls::{EM_SCROLLCARET, EM_SETLIMITTEXT, EM_SETSEL},
        Input::KeyboardAndMouse::SetFocus,
        WindowsAndMessaging::*,
    },
};

const FIELD: i32 = 101;
const CHECK: i32 = 102;
pub type ScriptCheck =
    Box<dyn Fn(&str) -> Result<(), (String, (usize, usize))> + std::panic::RefUnwindSafe>;
const MAX_UNITS: usize = 1024 * 1024;
thread_local! {
    static INITIAL: Cell<Option<(Vec<u16>,usize)>> = const { Cell::new(None) };
    static VALIDATOR: Cell<Option<ScriptCheck>> = const { Cell::new(None) };
    static CHECKED: Cell<bool> = const { Cell::new(false) };
    static CLIPPED: Cell<bool> = const { Cell::new(false) };
    static ANSWER: Cell<Option<Vec<u16>>> = const { Cell::new(None) };
}
#[cfg(test)]
thread_local! {
    static TEST_CHECK: Cell<bool> = const {Cell::new(false)};
    static TEST_NOTE: Cell<Vec<u16>> = const {Cell::new(Vec::new())};
    static TEST_CHANGE: Cell<bool> = const {Cell::new(false)};
    static TEST_BUTTON: Cell<i32> = const { Cell::new(IDCANCEL) };
}

#[cfg(feature = "menu-test")]
thread_local! {
    static PROBING: Cell<bool> = const { Cell::new(false) };
    static DRAFT: Cell<Option<(Vec<u16>, bool)>> = const { Cell::new(None) };
    static FEEDBACK: Cell<Vec<String>> = const { Cell::new(Vec::new()) };
}

#[cfg(feature = "menu-test")]
pub(super) fn probing() -> bool {
    PROBING.get()
}

/// Drive a single modal edit on this thread. The caller supplies Studio's F4 action.
#[cfg(feature = "menu-test")]
pub fn exercise_draft(draft: &str, save: bool, open: impl FnOnce()) -> Vec<String> {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            DRAFT.set(None);
            FEEDBACK.set(Vec::new());
            PROBING.set(false);
        }
    }
    assert!(!probing());
    let text = draft
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "\r\n");
    assert!(!text.contains('\0') && text.len() < MAX_UNITS);
    let _reset = Reset;
    PROBING.set(true);
    DRAFT.set(Some((text.encode_utf16().chain([0]).collect(), save)));
    open();
    FEEDBACK.take()
}

#[cfg(feature = "menu-test")]
unsafe fn check_and_correct(hwnd: HWND, field: HWND) {
    // SAFETY: WM_INITDIALOG provides the current dialog and its own edit control.
    // All messages are synchronous and the buffers stay alive until they return.
    unsafe {
        let Some((draft, save)) = DRAFT.take() else {
            EndDialog(hwnd, -1);
            return;
        };
        if SetDlgItemTextW(hwnd, FIELD, draft.as_ptr()) == 0 {
            EndDialog(hwnd, -1);
            return;
        }
        let note = || {
            let mut buffer = [0u16; 400];
            let n = GetDlgItemTextW(hwnd, 100, buffer.as_mut_ptr(), buffer.len() as i32);
            String::from_utf16_lossy(&buffer[..n as usize])
        };
        SendMessageW(hwnd, WM_COMMAND, CHECK as usize, 0);
        let rejected = note();
        SendMessageW(
            field,
            windows_sys::Win32::UI::Controls::EM_REPLACESEL,
            1,
            windows_sys::core::w!(";") as isize,
        );
        let changed = note();
        SendMessageW(hwnd, WM_COMMAND, CHECK as usize, 0);
        FEEDBACK.set(vec![rejected, changed, note()]);
        let button = if save { IDOK } else { IDCANCEL };
        SendMessageW(hwnd, WM_COMMAND, button as usize, 0);
        if CLIPPED.get() {
            EndDialog(hwnd, -1);
        }
    }
}

fn template(note: &str) -> Vec<u32> {
    super::rename::dialog_template(
        "Vetorim Script  |  Edit controller",
        "Consolas",
        [440, 270],
        [
            (0x82, 100, 0, [8, 6, 424, 26], note),
            (
                0x81,
                FIELD,
                WS_BORDER
                    | WS_TABSTOP
                    | WS_VSCROLL
                    | WS_HSCROLL
                    | (ES_AUTOHSCROLL | ES_AUTOVSCROLL | ES_MULTILINE | ES_WANTRETURN) as u32,
                [8, 34, 424, 204],
                "",
            ),
            (
                0x80,
                IDOK,
                WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
                [250, 245, 112, 18],
                "Save project copy",
            ),
            (0x80, CHECK, WS_TABSTOP, [8, 245, 100, 18], "Check script"),
            (0x80, IDCANCEL, WS_TABSTOP, [368, 245, 64, 18], "Cancel"),
        ],
    )
}

unsafe extern "system" fn dialog(hwnd: HWND, msg: u32, w: WPARAM, _: LPARAM) -> isize {
    // SAFETY: Controls belong to the modal dialog. All text buffers live until
    // the corresponding synchronous call returns. No pointers are retained.
    unsafe {
        if msg == WM_INITDIALOG {
            let Some((text, offset)) = INITIAL.take() else {
                EndDialog(hwnd, -1);
                return 1;
            };
            let field = GetDlgItem(hwnd, FIELD);
            SendMessageW(field, EM_SETLIMITTEXT, MAX_UNITS, 0);
            if SetDlgItemTextW(hwnd, FIELD, text.as_ptr()) == 0
                || GetWindowTextLengthW(field) as usize != text.len() - 1
            {
                EndDialog(hwnd, -1);
                return 1;
            }
            highlight::attach(field);
            let validator = VALIDATOR.take();
            if validator.is_none() {
                ShowWindow(GetDlgItem(hwnd, CHECK), SW_HIDE);
            }
            VALIDATOR.set(validator);
            SetFocus(field);
            SendMessageW(field, EM_SETSEL, offset, offset as isize);
            SendMessageW(field, EM_SCROLLCARET, 0, 0);
            #[cfg(feature = "menu-test")]
            if probing() {
                check_and_correct(hwnd, field);
                return 0;
            }
            #[cfg(test)]
            {
                if TEST_CHECK.replace(false) {
                    SendMessageW(hwnd, WM_COMMAND, CHECK as usize, 0);
                    let mut note = vec![0; 400];
                    let len = GetDlgItemTextW(hwnd, 100, note.as_mut_ptr(), note.len() as i32);
                    note.truncate(len as usize);
                    TEST_NOTE.set(note);
                }
                if TEST_CHANGE.replace(false) {
                    SendMessageW(
                        field,
                        windows_sys::Win32::UI::Controls::EM_REPLACESEL,
                        1,
                        windows_sys::core::w!("// edit ") as isize,
                    );
                }
                SendMessageW(hwnd, WM_COMMAND, TEST_BUTTON.get() as usize, 0);
            }
            return 0;
        }
        if msg == WM_COMMAND && w as u16 == FIELD as u16 && (w >> 16) as u32 == EN_MAXTEXT {
            CLIPPED.set(true);
        }
        if msg == WM_CLOSE || (msg == WM_COMMAND && w == IDCANCEL as usize) {
            EndDialog(hwnd, IDCANCEL as isize);
            return 1;
        }
        if msg == WM_COMMAND && w as u16 == FIELD as u16 && (w >> 16) as u32 == EN_CHANGE {
            highlight::diagnostic(GetDlgItem(hwnd, FIELD), None);
            if !CHECKED.replace(false) || CLIPPED.get() {
                return 0;
            }
            SetDlgItemTextW(
                hwnd,
                100,
                windows_sys::core::w!("Draft changed. Check again or save a project copy."),
            );
        }
        if msg == WM_COMMAND && (w == IDOK as usize || w == CHECK as usize) {
            let n = GetWindowTextLengthW(GetDlgItem(hwnd, FIELD)) as usize;
            if CLIPPED.get() || n >= MAX_UNITS {
                SetDlgItemTextW(
                    hwnd,
                    100,
                    windows_sys::core::w!(
                        "Input limit reached. Copy your work externally and cancel to avoid saving truncated text."
                    ),
                );
                return 1;
            }
            let mut text = vec![0; n + 1];
            if GetDlgItemTextW(hwnd, FIELD, text.as_mut_ptr(), text.len() as i32) as usize != n {
                EndDialog(hwnd, -1);
                return 1;
            }
            text.truncate(n);
            if w == CHECK as usize {
                let Some(check) = VALIDATOR.take() else {
                    return 1;
                };
                let source = String::from_utf16(&text);
                let (note, offset) = match source {
                    Ok(source) => {
                        match std::panic::catch_unwind(|| check(&source.replace("\r\n", "\n"))) {
                            Ok(Ok(())) => (
                                "Script valid for this scene. Draft not saved.".to_string(),
                                None,
                            ),
                            Ok(Err((error, position))) => {
                                (error, Some(caret_offset(&source, position)))
                            }
                            Err(_) => ("Script check failed. Draft not saved.".to_string(), None),
                        }
                    }
                    Err(_) => ("Invalid UTF-16 in script editor".to_string(), None),
                };
                VALIDATOR.set(Some(check));
                let note: Vec<_> = display_note(&note).encode_utf16().chain([0]).collect();
                SetDlgItemTextW(hwnd, 100, note.as_ptr());
                CHECKED.set(true);
                let field = GetDlgItem(hwnd, FIELD);
                SetFocus(field);
                highlight::diagnostic(field, offset);
                if let Some(at) = offset {
                    SendMessageW(field, EM_SETSEL, at, at as isize);
                    SendMessageW(field, EM_SCROLLCARET, 0, 0);
                }
                return 1;
            }
            ANSWER.set(Some(text));
            EndDialog(hwnd, IDOK as isize);
            return 1;
        }
    }
    0
}

// The compiler ignores the initial BOM. The edit control retains it and counts
// UTF-16 code units, including both units of each normalized CRLF.
fn caret_offset(text: &str, (line, column): (usize, usize)) -> usize {
    let mut offset = usize::from(text.starts_with('\u{feff}'));
    let source = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (i, row) in source.split("\r\n").enumerate() {
        if i == line.saturating_sub(1) {
            return offset
                + row
                    .chars()
                    .take(column.saturating_sub(1))
                    .map(char::len_utf16)
                    .sum::<usize>();
        }
        offset += row.encode_utf16().count() + 2;
    }
    0
}

fn display_note(note: &str) -> String {
    note.chars()
        .take(160)
        .collect::<String>()
        .replace('\0', " ")
        .replace('&', "&&")
}

#[cfg(test)]
fn show(
    owner: HWND,
    initial: &str,
    note: &str,
    position: (usize, usize),
) -> Result<Option<String>, String> {
    show_checked(owner, initial, note, position, None)
}

pub(super) fn show_checked(
    owner: HWND,
    initial: &str,
    note: &str,
    position: (usize, usize),
    check: Option<ScriptCheck>,
) -> Result<Option<String>, String> {
    if initial.contains('\0') {
        return Err("Cannot edit a controller containing NUL".into());
    }
    let text = initial
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "\r\n");
    let offset = caret_offset(&text, position);
    let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
    if text.len() > MAX_UNITS {
        return Err("Controller exceeds editor capacity".into());
    }
    let note = display_note(note);
    let data = template(&format!(" {note}"));
    INITIAL.set(Some((text, offset)));
    VALIDATOR.set(check);
    CHECKED.set(false);
    CLIPPED.set(false);
    ANSWER.set(None);
    // SAFETY: The DWORD-aligned template lives throughout the modal call.
    let code = unsafe {
        DialogBoxIndirectParamW(
            GetModuleHandleW(std::ptr::null()),
            data.as_ptr().cast(),
            owner,
            Some(dialog),
            0,
        )
    };
    VALIDATOR.set(None);
    INITIAL.set(None);
    if code == IDCANCEL as isize {
        return Ok(None);
    }
    let text = ANSWER
        .take()
        .filter(|_| code == IDOK as isize)
        .ok_or("Could not read the script editor")?;
    String::from_utf16(&text)
        .map(|value| Some(value.replace("\r\n", "\n")))
        .map_err(|_| "Invalid UTF-16 in script editor".into())
}

#[test]
fn check_script_dialog() {
    let run = |button, change, check| {
        TEST_CHECK.set(true);
        TEST_BUTTON.set(button);
        TEST_CHANGE.set(change);
        let result = show_checked(
            std::ptr::null_mut(),
            "first\n🎨broken",
            "Edit",
            (1, 1),
            Some(check),
        )
        .unwrap();
        assert!(VALIDATOR.take().is_none());
        (result, String::from_utf16(&TEST_NOTE.take()).unwrap())
    };
    let (result, note) = run(
        IDCANCEL,
        false,
        Box::new(|text| {
            if text == "first\n🎨broken" {
                Ok(())
            } else {
                Err(("Bad text".into(), (1, 1)))
            }
        }),
    );
    assert!(
        result.is_none() && note.contains("Draft not saved"),
        "{note}"
    );
    let (result, note) = run(
        IDOK,
        true,
        Box::new(|_| Err(("2:2: invalid".into(), (2, 2)))),
    );
    assert_eq!(note, "2:2: invalid");
    assert_eq!(result.as_deref(), Some("first\n🎨// edit broken"));
    assert!(!CHECKED.get());
    let (result, _) = run(IDOK, false, Box::new(|_| Ok(())));
    assert_eq!(result.as_deref(), Some("first\n🎨broken"));
}

#[test]
fn native_diagnostic_caret() {
    let long = "// more\n".repeat(5000);
    for (text, position, expected) in [
        (
            "\u{feff}/*🎨*/\tbroken",
            (1, 7),
            "\u{feff}/*🎨*/\t// edit broken",
        ),
        ("a\r\né🎨b", (2, 3), "a\né🎨// edit b"),
        ("a\rb\nc", (2, 20), "a\nb// edit \nc"),
        ("a\n\nb", (2, 1), "a\n// edit \nb"),
        ("a\n", (2, 1), "a\n// edit "),
        ("a", (999, 2), "// edit a"),
        (
            &format!("{long}🎨b"),
            (5001, 2),
            &format!("{long}🎨// edit b"),
        ),
    ] {
        TEST_BUTTON.set(IDOK);
        TEST_CHANGE.set(true);
        let edited = show(std::ptr::null_mut(), text, "Retry", position)
            .unwrap()
            .unwrap();
        assert!(edited == expected, "Incorrect caret for {position:?}");
    }
}

#[test]
fn native_controller_dialog() {
    let run = |button, initial: &str| {
        TEST_BUTTON.set(button);
        show(std::ptr::null_mut(), initial, "Save a new copy", (2, 1))
    };
    let text = format!(
        "// λ 🎨\n{}\npublic class Example {{}}",
        "// hello\n".repeat(5500)
    );
    assert_eq!(run(IDOK, &text).unwrap().as_deref(), Some(text.as_str()));
    assert_eq!(run(IDOK, "a\r\nb").unwrap().as_deref(), Some("a\nb"));
    TEST_CHANGE.set(true);
    assert_eq!(run(IDOK, "a\nb").unwrap().as_deref(), Some("a\n// edit b"));
    assert_eq!(run(IDCANCEL, "discard").unwrap(), None);
    assert!(run(IDOK, "bad\0text").is_err());
}
