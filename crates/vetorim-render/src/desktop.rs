//! Adaptador temporário GDI. Todos os handles pertencem à thread da janela.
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
            Input::KeyboardAndMouse::{GetKeyState, ReleaseCapture, SetCapture, VK_CONTROL},
            WindowsAndMessaging::*,
        },
    },
    core::w,
};
// WM_CLOSE também chega sincronamente via WM_SYSCOMMAND.
thread_local! {static CLOSING:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};}
const BAR: i32 = 42;
fn color(rgb: u32) -> u32 {
    rgb.swap_bytes() >> 8
}
unsafe extern "system" fn window(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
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
// SAFETY: dc é um contexto de memória válido com bitmap selecionado.
unsafe fn paint(dc: HDC, f: &Frame) {
    unsafe {
        let brush = GetStockObject(DC_BRUSH);
        let old = SelectObject(dc, brush);
        let pen = SelectObject(dc, GetStockObject(NULL_PEN));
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
                Shape::Triangle => {
                    let pts = fig.triangle().map(|v| POINT { x: v.x, y: v.y });
                    Polygon(dc, pts.as_ptr(), 3);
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
        if let Some((a, b)) = f.path {
            let previous = SelectObject(dc, GetStockObject(DC_PEN));
            SetDCPenColor(dc, color(0x122039));
            SetDCBrushColor(dc, color(0x50ffdb));
            let count = ((b.x - a.x).abs().max((b.y - a.y).abs()) / 10).max(1);
            for i in 1..count {
                let x = a.x + (b.x - a.x) * i / count;
                let y = a.y + (b.y - a.y) * i / count;
                Ellipse(dc, x - 2, y - 2, x + 3, y + 3);
            }
            Ellipse(dc, b.x - 7, b.y - 7, b.x + 8, b.y + 8);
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
pub fn run(title: &str, update: impl FnMut(&[Input], u64) -> Frame) -> Result<(), String> {
    window_loop(title, update, false)
}
fn window_loop(
    title: &str,
    mut update: impl FnMut(&[Input], u64) -> Frame,
    smoke: bool,
) -> Result<(), String> {
    // SAFETY: strings UTF-16 válidas durante as chamadas. Objetos GDI são
    // desmarcados antes de serem destruídos e nenhum handle sai deste loop.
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
        AdjustWindowRect(&mut rect, style, 0);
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
        let screen = GetDC(hwnd);
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, WIDTH, HEIGHT + BAR);
        ReleaseDC(hwnd, screen);
        if dc.is_null() || bitmap.is_null() {
            DeleteObject(bitmap);
            DeleteDC(dc);
            DestroyWindow(hwnd);
            return Err("Falha ao criar buffer gráfico".into());
        }
        let original = SelectObject(dc, bitmap);
        let font = CreateFontW(-16, 0, 0, 0, 500, 0, 0, 0, 1, 0, 0, 5, 0, w!("Segoe UI"));
        let initial_font = SelectObject(dc, font);
        if smoke {
            PostMessageW(hwnd, WM_KEYDOWN, 32, 0);
        } else {
            ShowWindow(hwnd, SW_SHOW);
        }
        let mut last = Instant::now();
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
                        inputs.push(Input::Target(p))
                    }
                    WM_MOUSEMOVE if msg.wParam & 1 != 0 => inputs.push(Input::Drag(p)),
                    WM_LBUTTONUP | WM_RBUTTONUP => {
                        targeting = false;
                        ReleaseCapture();
                        inputs.push(Input::Up)
                    }
                    WM_KEYDOWN if msg.lParam & (1 << 30) == 0 => {
                        inputs.push(match (GetKeyState(VK_CONTROL as i32) < 0, msg.wParam) {
                            (true, 90) => Input::Undo,
                            (true, 89) => Input::Redo,
                            _ => Input::Key(msg.wParam as u32),
                        })
                    }
                    _ => {}
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let now = Instant::now();
            let ms = (now - last).as_millis() as u64;
            last += Duration::from_millis(ms);
            let frame = update(&inputs, ms);
            if CLOSING.replace(false)
                && (!frame.dirty
                    || MessageBoxW(
                        hwnd,
                        w!(
                            "Descartar alterações não salvas? Escolha Não para voltar e salvar com S."
                        ),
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
                paint(dc, &frame);
                let dst = GetDC(hwnd);
                BitBlt(dst, 0, 0, WIDTH, HEIGHT + BAR, dc, 0, 0, SRCCOPY);
                ReleaseDC(hwnd, dst);
            }
            std::thread::sleep(Duration::from_millis(16).saturating_sub(now.elapsed()));
        }
        SelectObject(dc, initial_font);
        DeleteObject(font);
        SelectObject(dc, original);
        DeleteObject(bitmap);
        DeleteDC(dc);
        Ok(())
    }
}
#[test]
fn hidden_window() {
    let mut received = false;
    window_loop(
        "Vetorim test",
        |inputs, _| {
            received |= inputs.iter().any(|e| matches!(e, Input::Key(32)));
            Frame {
                dirty: false,
                path: None,
                background: 0,
                figures: vec![],
                selected: None,
                status: String::new(),
            }
        },
        true,
    )
    .unwrap();
    assert!(received);
}
#[test]
fn pixels() {
    unsafe {
        let screen = GetDC(null_mut());
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, WIDTH, HEIGHT + BAR);
        ReleaseDC(null_mut(), screen);
        let old = SelectObject(dc, bitmap);
        paint(
            dc,
            &Frame {
                dirty: false,
                path: Some((Point { x: 40, y: 100 }, Point { x: 180, y: 100 })),
                background: 0,
                figures: vec![],
                selected: None,
                status: String::new(),
            },
        );
        assert_eq!(GetPixel(dc, 180, 100), color(0x50ffdb));
        for shape in [Shape::Triangle, Shape::Ellipse, Shape::Rect] {
            paint(
                dc,
                &Frame {
                    dirty: false,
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
            );
            assert_eq!(GetPixel(dc, 70, 70), color(0x55ffee));
            assert_eq!(GetPixel(dc, 5, 5), color(0x112233));
        }
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
    }
}
