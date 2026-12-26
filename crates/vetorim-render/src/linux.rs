//! Fixed-size desktop presentation on X11 or XWayland.
use super::Input;
use vetorim_core::{HEIGHT, Point, WIDTH};

const ROW: usize = WIDTH as usize * 4;

fn rows_per_request(limit: usize) -> Result<usize, &'static str> {
    // Use the server's ordinary request limit, reserving room for the header.
    let n = limit.saturating_sub(32) / ROW;
    if n == 0 {
        return Err("X11 image request too small for a stage row");
    }
    Ok(n.min(HEIGHT as usize))
}

fn supported(depth: u8, bits: u8, little: bool, masks: [u32; 3]) -> bool {
    depth == 24 && bits == 32 && little && masks == [0xff0000, 0xff00, 0xff]
}

fn click(button: u8, x: i16, y: i16) -> Option<Input> {
    let p = Point {
        x: x.into(),
        y: y.into(),
    };
    (button == 1 && (0..WIDTH).contains(&p.x) && (0..HEIGHT).contains(&p.y))
        .then_some(Input::Down(p))
}

#[derive(Default)]
struct Pointer(Option<u8>);
impl Pointer {
    fn press(&mut self, studio: bool, shift: bool, button: u8, x: i16, y: i16) -> Option<Input> {
        if self.0.is_some() {
            return None;
        }
        let Input::Down(pos) = click(1, x, y)? else {
            return None;
        };
        let input = match button {
            1 if studio && shift => Input::ShiftDown(pos),
            1 => Input::Down(pos),
            3 if studio => Input::Target(pos),
            _ => return None,
        };
        if studio {
            self.0 = Some(button);
        }
        Some(input)
    }
    fn motion(&self, x: i16, y: i16) -> Option<Input> {
        let p = Point {
            x: x.into(),
            y: y.into(),
        };
        match self.0 {
            Some(1) => Some(Input::Drag(p)),
            Some(3) => Some(Input::TargetDrag(p)),
            _ => None,
        }
    }
    fn release(&mut self, button: u8) -> Option<Input> {
        if self.0 == Some(button) {
            self.finish()
        } else {
            None
        }
    }
    fn finish(&mut self) -> Option<Input> {
        self.0.take().map(|_| Input::Up)
    }
}

fn key(held: &mut [bool; 256], code: u8, symbol: u32) -> Option<Input> {
    if std::mem::replace(&mut held[code as usize], true) {
        return None;
    }
    match symbol {
        0xff51..=0xff54 => shortcut(symbol, false, false),
        32 => Some(Input::Key(32)),
        82 | 114 => Some(Input::Key(82)),
        _ => None,
    }
}

// Base-group keysyms cannot distinguish alternate layouts selected by extra modifiers.
fn studio_shortcut(sym: u32, state: u16) -> Option<Input> {
    // Mod1, Mod3, Mod4 and Mod5. Leave Caps Lock and conventional Num Lock alone.
    const EXTRA_MODIFIERS: u16 = (1 << 3) | (1 << 5) | (1 << 6) | (1 << 7);
    if state & EXTRA_MODIFIERS != 0 {
        return None;
    }
    let command = shortcut(sym, state & 1 != 0, state & 4 != 0)?;
    const LOCKS: u16 = (1 << 1) | (1 << 4);
    if matches!(command, Input::Capture | Input::Open) && state & !LOCKS != 4 {
        return None;
    }
    Some(command)
}

fn shortcut(sym: u32, shift: bool, ctrl: bool) -> Option<Input> {
    let k = match sym {
        97..=122 => sym - 32,
        65..=90 | 48..=57 | 32 => sym,
        0xffc2 if !shift && !ctrl => 116,
        0xffc3 if !shift && !ctrl => 117,
        0xffc4 if !shift && !ctrl => 118,
        0xffc5 if !shift && !ctrl => 119,
        0xffc6 if !shift && !ctrl => 120,
        0xffc8 if !shift && !ctrl => 122,
        0xffc0 if !shift && !ctrl => 114,
        0xff08 => 8,
        0xff09 => 9,
        0xff0d | 0xff8d if !shift => 13,
        0xff1b => 27,
        0xff57 => 35,
        0xff50 => 36,
        0xff51..=0xff54 => sym - 0xff51 + 37,
        0xff55 => 33,
        0xff56 => 34,
        0xffff => 46,
        91 if !shift && !ctrl => 219,
        93 if !shift && !ctrl => 221,
        43 | 61 | 0xffab => 187,
        45 | 0xffad => 189,
        _ => return None,
    };
    if ctrl {
        return match k {
            37..=40 if !shift => {
                use vetorim_core::Arrow::*;
                Some(Input::Resize([Left, Up, Right, Down][(k - 37) as usize]))
            }
            48..=57 if !shift => Some(Input::SeekTenth((k - 48) as u8)),
            66 if !shift => Some(Input::Capture),
            71 if !shift => Some(Input::AllTargets),
            78 if !shift => Some(Input::New),
            79 if !shift => Some(Input::Open),
            90 => Some(Input::Undo),
            89 => Some(Input::Redo),
            _ => None,
        };
    }
    if !shift && (37..=40).contains(&k) {
        use vetorim_core::Arrow::*;
        return Some(Input::Arrow([Left, Up, Right, Down][(k - 37) as usize]));
    }
    Some(if shift && matches!(k,8|9|33|34|37..=40|52..=57|65..=90) {
        Input::ShiftKey(k)
    } else {
        Input::Key(k)
    })
}

#[derive(Default)]
struct ClosePrompt(bool);
impl ClosePrompt {
    fn request(&mut self, dirty: bool) -> bool {
        self.0 = dirty;
        !dirty
    }
    fn respond(&mut self, sym: u32, state: u16) -> bool {
        if !self.0 {
            return false;
        }
        if sym == 0xff1b {
            self.0 = false;
        }
        // X11 core state. Ignore conventional Caps Lock and Num Lock toggles only.
        const LOCKS: u16 = (1 << 1) | (1 << 4);
        state & !LOCKS == 1 && sym == 0xffc9
    }
}

#[cfg(target_os = "linux")]
pub(super) fn run(
    title: &str,
    studio: bool,
    update: impl FnMut(&[Input], u64) -> super::Frame,
) -> Result<(), Box<dyn std::error::Error>> {
    window_loop(
        title,
        studio,
        update,
        #[cfg(test)]
        false,
    )
}

#[cfg(target_os = "linux")]
fn window_loop(
    title: &str,
    studio: bool,
    mut update: impl FnMut(&[Input], u64) -> super::Frame,
    #[cfg(test)] hidden: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::time::{Duration, Instant};
    use x11rb::{
        connection::Connection,
        properties::WmSizeHints,
        protocol::{
            Event,
            xkb::{self, ConnectionExt as _},
            xproto::*,
        },
        wrapper::ConnectionExt as _,
    };
    let (conn, index) = x11rb::connect(None)?;
    let setup = conn.setup();
    let screen = &setup.roots[index];
    let visual = screen
        .allowed_depths
        .iter()
        .flat_map(|d| &d.visuals)
        .find(|v| v.visual_id == screen.root_visual)
        .ok_or("Missing X11 root visual")?;
    let format = setup
        .pixmap_formats
        .iter()
        .find(|f| f.depth == screen.root_depth)
        .ok_or("Missing X11 pixmap format")?;
    if visual.class != VisualClass::TRUE_COLOR
        || !supported(
            screen.root_depth,
            format.bits_per_pixel,
            setup.image_byte_order == ImageOrder::LSB_FIRST,
            [visual.red_mask, visual.green_mask, visual.blue_mask],
        )
    {
        return Err("Expected 24-bit TrueColor X11 with little-endian BGRX pixels".into());
    }
    let rows = rows_per_request(usize::from(setup.maximum_request_length) * 4)?;
    if !conn.xkb_use_extension(1, 0)?.reply()?.supported {
        return Err("XKB unavailable".into());
    }
    let repeat = xkb::PerClientFlag::DETECTABLE_AUTO_REPEAT;
    let zero = xkb::BoolCtrl::default();
    let flags = conn
        .xkb_per_client_flags(
            xkb::ID::USE_CORE_KBD.into(),
            repeat,
            repeat,
            zero,
            zero,
            zero,
        )?
        .reply()?;
    if flags.value & repeat != repeat {
        return Err("XKB detectable repeat unavailable".into());
    }
    let load_keys = || {
        conn.get_keyboard_mapping(setup.min_keycode, setup.max_keycode - setup.min_keycode + 1)?
            .reply()
    };
    let mut keys = load_keys()?;
    let mut gpu = super::gpu::Offscreen::new()?;
    eprintln!(
        "Vetorim: {} {:?} via {:?}",
        gpu.adapter.name, gpu.adapter.device_type, gpu.adapter.backend
    );
    let win = conn.generate_id()?;
    let pixmap = conn.generate_id()?;
    let gc = conn.generate_id()?;
    let font = conn.generate_id()?;
    let w = WIDTH as u16;
    let h = HEIGHT as u16 + 42;
    let mask = EventMask::BUTTON_PRESS
        | EventMask::KEY_PRESS
        | EventMask::KEY_RELEASE
        | EventMask::FOCUS_CHANGE
        | EventMask::STRUCTURE_NOTIFY
        | EventMask::EXPOSURE;
    let mask = if studio {
        mask | EventMask::BUTTON_RELEASE | EventMask::BUTTON_MOTION
    } else {
        mask
    };
    conn.create_window(
        screen.root_depth,
        win,
        screen.root,
        0,
        0,
        w,
        h,
        0,
        WindowClass::INPUT_OUTPUT,
        screen.root_visual,
        &CreateWindowAux::new().event_mask(mask),
    )?
    .check()?;
    let mut hints = WmSizeHints::new();
    hints.min_size = Some((w.into(), h.into()));
    hints.max_size = hints.min_size;
    hints.set_normal_hints(&conn, win)?.check()?;
    let protocols = conn.intern_atom(false, b"WM_PROTOCOLS")?.reply()?.atom;
    let delete = conn.intern_atom(false, b"WM_DELETE_WINDOW")?.reply()?.atom;
    conn.change_property32(PropMode::REPLACE, win, protocols, AtomEnum::ATOM, &[delete])?
        .check()?;
    conn.change_property8(
        PropMode::REPLACE,
        win,
        AtomEnum::WM_NAME,
        AtomEnum::STRING,
        title.as_bytes(),
    )?
    .check()?;
    conn.create_pixmap(screen.root_depth, pixmap, win, w, h)?
        .check()?;
    conn.open_font(font, b"fixed")?.check()?;
    conn.create_gc(
        gc,
        pixmap,
        &CreateGCAux::new()
            .foreground(screen.white_pixel)
            .background(screen.black_pixel)
            .font(font)
            .graphics_exposures(0),
    )?
    .check()?;
    conn.change_gc(gc, &ChangeGCAux::new().foreground(screen.black_pixel))?;
    conn.poly_fill_rectangle(
        pixmap,
        gc,
        &[Rectangle {
            x: 0,
            y: HEIGHT as i16,
            width: w,
            height: 42,
        }],
    )?;
    conn.change_gc(gc, &ChangeGCAux::new().foreground(screen.white_pixel))?;
    #[cfg(test)]
    let mut test_frames = 0;
    #[cfg(test)]
    let visible = !hidden;
    #[cfg(not(test))]
    let visible = true;
    if visible {
        conn.map_window(win)?.check()?;
    }
    let mut held = [false; 256];
    let mut clock = super::FrameClock::new(Instant::now());
    // Production waits for the first map. The hidden pixmap test never maps.
    let mut unmapped = visible;
    let mut inputs = Vec::new();
    let mut scratch = Vec::new();
    let mut pointer = Pointer::default();
    let mut prompt = ClosePrompt::default();
    loop {
        inputs.clear();
        let mut closing = false;
        let mut interrupted = prompt.0;
        for _ in 0..512 {
            let Some(event) = conn.poll_for_event()? else {
                break;
            };
            match event {
                Event::Error(err) => return Err(format!("X11 error {err:?}").into()),
                Event::ClientMessage(e)
                    if e.window == win
                        && e.type_ == protocols
                        && e.format == 32
                        && e.data.as_data32()[0] == delete =>
                {
                    if !studio {
                        conn.destroy_window(win)?.check()?;
                        return Ok(());
                    }
                    inputs.extend(pointer.finish());
                    closing = true;
                    break;
                }
                Event::DestroyNotify(e) if e.window == win => {
                    if studio {
                        return Err("Studio window was destroyed unexpectedly".into());
                    }
                    return Ok(());
                }
                Event::ButtonPress(e) if !prompt.0 => inputs.extend(pointer.press(
                    studio,
                    e.state.intersects(KeyButMask::SHIFT),
                    e.detail,
                    e.event_x,
                    e.event_y,
                )),
                Event::ButtonRelease(e) => inputs.extend(pointer.release(e.detail)),
                Event::MotionNotify(e) => inputs.extend(pointer.motion(e.event_x, e.event_y)),
                Event::KeyPress(e) => {
                    if let Some(i) = e.detail.checked_sub(setup.min_keycode)
                        && let Some(sym) = keys
                            .keysyms
                            .get(i as usize * keys.keysyms_per_keycode as usize)
                    {
                        if !studio {
                            if !(0xff51..=0xff54).contains(sym)
                                || !e.state.intersects(
                                    KeyButMask::CONTROL
                                        | KeyButMask::SHIFT
                                        | KeyButMask::MOD1
                                        | KeyButMask::MOD4,
                                )
                            {
                                inputs.extend(key(&mut held, e.detail, *sym));
                            } else {
                                held[e.detail as usize] = true;
                            }
                        } else if !std::mem::replace(&mut held[e.detail as usize], true) {
                            if prompt.0 {
                                if prompt.respond(*sym, e.state.into()) {
                                    conn.destroy_window(win)?.check()?;
                                    return Ok(());
                                }
                            } else {
                                inputs.extend(studio_shortcut(*sym, e.state.into()));
                            }
                        }
                    }
                }
                Event::KeyRelease(e) => held[e.detail as usize] = false,
                Event::MapNotify(e) if e.window == win => {
                    unmapped = false;
                    interrupted = true;
                }
                Event::UnmapNotify(e) if e.window == win => {
                    unmapped = true;
                    interrupted = true;
                    held.fill(false);
                    inputs.extend(pointer.finish());
                }
                Event::FocusOut(_) => {
                    held.fill(false);
                    inputs.extend(pointer.finish());
                }
                Event::MappingNotify(_) => keys = load_keys()?,
                _ => {}
            }
        }
        let now = Instant::now();
        let ms = clock.tick(now, unmapped, interrupted || prompt.0);
        if unmapped && inputs.is_empty() && !closing {
            std::thread::sleep(Duration::from_millis(32));
            continue;
        }
        let mut frame = update(&inputs, ms);
        if closing && prompt.request(frame.dirty) {
            conn.destroy_window(win)?.check()?;
            return Ok(());
        }
        if unmapped {
            continue;
        }
        if prompt.0 {
            frame.status =
                "Unsaved changes    |    Esc  Keep editing    |    Shift+F12  Discard and close"
                    .into();
        }
        let pixels = gpu.stage(frame.background, &frame.figures)?;
        let pixels = super::guides::compose(pixels, &frame, &mut scratch);
        for (index, chunk) in pixels.chunks(rows * ROW).enumerate() {
            conn.put_image(
                ImageFormat::Z_PIXMAP,
                pixmap,
                gc,
                w,
                (chunk.len() / ROW) as u16,
                0,
                (index * rows) as i16,
                0,
                screen.root_depth,
                chunk,
            )?;
        }
        let mut text = [b' '; 120];
        for (dst, ch) in text.iter_mut().zip(frame.status.chars()) {
            *dst = if ch.is_ascii() { ch as u8 } else { b'|' };
        }
        conn.image_text8(pixmap, gc, 12, HEIGHT as i16 + 25, &text)?;
        if visible {
            conn.copy_area(pixmap, win, gc, 0, 0, 0, 0, w, h)?.check()?;
        }
        #[cfg(test)]
        if hidden {
            test_frames += 1;
            assert_eq!(
                conn.get_window_attributes(win)?.reply()?.map_state,
                MapState::UNMAPPED
            );
            if studio {
                let send_key = |symbol, state| -> Result<(), Box<dyn std::error::Error>> {
                    let index = keys
                        .keysyms
                        .chunks_exact(keys.keysyms_per_keycode as usize)
                        .position(|row| row[0] == symbol)
                        .ok_or("Missing Studio test keysym")?;
                    for kind in [KEY_PRESS_EVENT, KEY_RELEASE_EVENT] {
                        conn.send_event(
                            false,
                            win,
                            EventMask::NO_EVENT,
                            KeyPressEvent {
                                response_type: kind,
                                detail: setup.min_keycode + index as u8,
                                event: win,
                                state,
                                same_screen: true,
                                ..Default::default()
                            },
                        )?
                        .check()?;
                    }
                    Ok(())
                };
                let close = || -> Result<(), Box<dyn std::error::Error>> {
                    conn.send_event(
                        false,
                        win,
                        EventMask::NO_EVENT,
                        ClientMessageEvent::new(32, win, protocols, [delete, 0, 0, 0, 0]),
                    )?
                    .check()?;
                    Ok(())
                };
                match test_frames {
                    1 => {
                        send_key(50, KeyButMask::default())?;
                        close()?;
                    }
                    2 => {
                        assert!(prompt.0);
                        send_key(0xffc9, KeyButMask::SHIFT | KeyButMask::CONTROL)?;
                        send_key(0xffc9, KeyButMask::SHIFT | KeyButMask::MOD1)?;
                        send_key(0xff1b, KeyButMask::default())?;
                    }
                    3 => {
                        assert!(!prompt.0);
                        close()?;
                    }
                    4 => {
                        assert!(prompt.0);
                        send_key(0xffc9, KeyButMask::SHIFT)?;
                    }
                    _ => return Err("Hidden Studio did not close".into()),
                }
                continue;
            }
            match test_frames {
                1 => {
                    let data = conn
                        .get_image(ImageFormat::Z_PIXMAP, pixmap, 0, 0, w, h, u32::MAX)?
                        .reply()?
                        .data;
                    assert_eq!(data.len(), ROW * h as usize);
                    // X11 depth 24 leaves the fourth byte undefined.
                    for y in 0..HEIGHT as usize {
                        let offset = y * ROW;
                        assert_eq!(&data[offset..offset + 3], &[0x56, 0x34, 0x12]);
                        let sample = offset + 450 * 4;
                        let expected = if (100..430).contains(&y) {
                            [0x21, 0x43, 0x65]
                        } else {
                            [0x56, 0x34, 0x12]
                        };
                        assert_eq!(&data[sample..sample + 3], &expected);
                    }
                    assert!(
                        data[HEIGHT as usize * ROW..]
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .any(|pixel| pixel[..3] == [255; 3])
                    );
                    conn.send_event(
                        false,
                        win,
                        EventMask::NO_EVENT,
                        ButtonPressEvent {
                            response_type: BUTTON_PRESS_EVENT,
                            event: win,
                            detail: 1,
                            event_x: 450,
                            event_y: 270,
                            same_screen: true,
                            ..Default::default()
                        },
                    )?
                    .check()?;
                    for (symbol, kind) in [
                        (32, KEY_PRESS_EVENT),
                        (32, KEY_PRESS_EVENT),
                        (32, KEY_RELEASE_EVENT),
                        (114, KEY_PRESS_EVENT),
                    ] {
                        let index = keys
                            .keysyms
                            .chunks_exact(keys.keysyms_per_keycode as usize)
                            .position(|row| row[0] == symbol || (symbol == 114 && row[0] == 82))
                            .ok_or("Missing test keysym")?;
                        conn.send_event(
                            false,
                            win,
                            EventMask::NO_EVENT,
                            KeyPressEvent {
                                response_type: kind,
                                detail: setup.min_keycode + index as u8,
                                event: win,
                                same_screen: true,
                                ..Default::default()
                            },
                        )?
                        .check()?;
                    }
                }
                2 => {
                    let sample = conn
                        .get_image(ImageFormat::Z_PIXMAP, pixmap, 450, 270, 1, 1, u32::MAX)?
                        .reply()?;
                    assert_eq!(&sample.data[..3], &[0x43, 0xcf, 0xff]);
                    conn.send_event(
                        false,
                        win,
                        EventMask::NO_EVENT,
                        ClientMessageEvent::new(32, win, protocols, [delete, 0, 0, 0, 0]),
                    )?
                    .check()?;
                }
                _ => return Err("Hidden window did not close".into()),
            }
        }
        std::thread::sleep(Duration::from_millis(16).saturating_sub(now.elapsed()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(target_os = "linux")]
    #[ignore = "requires a Linux X11 display and Vulkan adapter"]
    fn hidden_player_window() {
        let mut frames = 0;
        window_loop(
            "Vetorim private test",
            false,
            |inputs, _| {
                frames += 1;
                if frames == 1 {
                    assert!(inputs.is_empty());
                } else {
                    assert_eq!(
                        inputs,
                        &[
                            Input::Down(Point { x: 450, y: 270 }),
                            Input::Key(32),
                            Input::Key(82)
                        ]
                    );
                }
                crate::Frame {
                    background: 0x123456,
                    dirty: false,
                    active_point: (frames == 2).then_some(Point { x: 450, y: 270 }),
                    path: (frames == 2)
                        .then(|| vec![Point { x: 350, y: 270 }, Point { x: 450, y: 270 }]),
                    selected: (frames == 2).then_some(0),
                    status: "Player test".into(),
                    figures: vec![vetorim_vector::Figure {
                        gradient: None,
                        transform: None,
                        alpha: 255,
                        shape: vetorim_core::Shape::Rect,
                        pos: Point { x: 400, y: 100 },
                        size: Point { x: 100, y: 330 },
                        rgb: 0x654321,
                    }],
                }
            },
            true,
        )
        .unwrap();
        assert_eq!(frames, 2);
    }
    #[test]
    #[cfg(target_os = "linux")]
    #[ignore = "requires a Linux X11 display and Vulkan adapter"]
    fn hidden_studio_window() {
        let mut frames = 0;
        let mut dirty = false;
        window_loop(
            "Vetorim private Studio test",
            true,
            |events, _| {
                frames += 1;
                if frames == 2 {
                    assert_eq!(events, &[Input::Key(50)]);
                    dirty = true;
                } else {
                    assert!(events.is_empty());
                }
                crate::Frame {
                    dirty,
                    background: 0,
                    active_point: None,
                    path: None,
                    selected: None,
                    status: "Edit".into(),
                    figures: vec![],
                }
            },
            true,
        )
        .unwrap();
        assert_eq!(frames, 4);
    }
    #[test]
    fn image_layout_and_chunk_limits() {
        let masks = [0xff0000, 0xff00, 0xff];
        assert!(supported(24, 32, true, masks));
        assert!(!supported(24, 24, true, masks));
        assert!(!supported(24, 32, false, masks));
        assert!(!supported(30, 32, true, masks));
        assert!(!supported(24, 32, true, [0xff, 0xff00, 0xff0000]));
        assert!(rows_per_request(ROW + 31).is_err());
        for limit in [ROW + 32, 16384, 65535 * 4] {
            let rows = rows_per_request(limit).unwrap();
            assert!(rows * ROW + 32 <= limit);
            let bytes = vec![0; ROW * HEIGHT as usize];
            let chunks: Vec<_> = bytes.chunks(rows * ROW).collect();
            assert!(
                chunks
                    .iter()
                    .all(|c| c.len() % ROW == 0 && c.len() + 32 <= limit)
            );
            assert_eq!(
                chunks.iter().map(|c| c.len() / ROW).sum::<usize>(),
                HEIGHT as usize
            );
        }
    }
    #[test]
    fn studio_controls() {
        let mut pointer = Pointer::default();
        let pos = Point { x: 8, y: 40 };
        assert_eq!(pointer.press(false, true, 1, 8, 40), Some(Input::Down(pos)));
        assert_eq!(
            pointer.press(true, true, 1, 8, 40),
            Some(Input::ShiftDown(pos))
        );
        assert_eq!(pointer.motion(8, 40), Some(Input::Drag(pos)));
        assert_eq!(pointer.release(1), Some(Input::Up));
        assert_eq!(pointer.press(true, false, 1, 8, 540), None);
        assert_eq!(pointer.motion(8, 40), None);
        assert_eq!(
            pointer.press(true, false, 3, 8, 40),
            Some(Input::Target(pos))
        );
        assert_eq!(pointer.motion(8, 40), Some(Input::TargetDrag(pos)));
        assert_eq!(pointer.release(1), None);
        assert_eq!(pointer.finish(), Some(Input::Up));
        assert_eq!(pointer.motion(8, 40), None);
        assert_eq!(pointer.press(true, false, 1, 8, 40), Some(Input::Down(pos)));
        assert_eq!(pointer.motion(8, 40), Some(Input::Drag(pos)));
        assert_eq!(pointer.release(1), Some(Input::Up));
        for (sym, k) in [
            (0xff09, 9),
            (0xff50, 36),
            (0xffff, 46),
            (0xff08, 8),
            (0xff55, 33),
            (61, 187),
            (45, 189),
            (115, 83),
            (101, 69),
            (50, 50),
        ] {
            assert_eq!(shortcut(sym, false, false), Some(Input::Key(k)));
        }
        for (sym, key) in [(0xff55, 33), (0xff56, 34)] {
            assert_eq!(shortcut(sym, true, false), Some(Input::ShiftKey(key)));
            assert_eq!(shortcut(sym, false, false), Some(Input::Key(key)));
            assert_eq!(shortcut(sym, true, true), None);
        }
        assert_eq!(shortcut(0xff08, true, false), Some(Input::ShiftKey(8)));
        assert_eq!(shortcut(0xff08, false, false), Some(Input::Key(8)));
        assert_eq!(shortcut(0xff08, true, true), None);
        assert_eq!(studio_shortcut(120, 1), Some(Input::ShiftKey(88)));
        assert_eq!(studio_shortcut(122, 1), Some(Input::ShiftKey(90)));
        assert_eq!(studio_shortcut(114, 1), Some(Input::ShiftKey(82)));
        assert_eq!(studio_shortcut(97, 1), Some(Input::ShiftKey(65)));
        assert_eq!(studio_shortcut(102, 1), Some(Input::ShiftKey(70)));
        assert_eq!(studio_shortcut(121, 1), Some(Input::ShiftKey(89)));
        assert_eq!(studio_shortcut(121, 4), Some(Input::Redo));
        assert_eq!(studio_shortcut(103, 4), Some(Input::AllTargets));
        assert_eq!(studio_shortcut(103, 4 | 128), None);
        assert_eq!(studio_shortcut(0xffc3, 0), Some(Input::Key(117)));
        assert_eq!(studio_shortcut(0xffc4, 0), Some(Input::Key(118)));
        assert_eq!(studio_shortcut(0xffc5, 0), Some(Input::Key(119)));
        assert_eq!(studio_shortcut(0xffc8, 0), Some(Input::Key(122)));
        assert_eq!(studio_shortcut(0xffc6, 0), Some(Input::Key(120)));
        assert_eq!(studio_shortcut(0xffc0, 0), Some(Input::Key(114)));
        assert_eq!(studio_shortcut(0xffc2, 0), Some(Input::Key(116)));
        for mask in [1, 4, 8, 64] {
            assert_eq!(studio_shortcut(0xffc2, mask), None);
            assert_eq!(studio_shortcut(0xffc3, mask), None);
            assert_eq!(studio_shortcut(0xffc4, mask), None);
            assert_eq!(studio_shortcut(0xffc5, mask), None);
            assert_eq!(studio_shortcut(0xffc8, mask), None);
            assert_eq!(studio_shortcut(0xffc6, mask), None);
            assert_eq!(studio_shortcut(0xffc0, mask), None);
        }
        assert_eq!(studio_shortcut(116, 4), None);
        for code in [66, 67, 71, 74, 75, 76, 78, 80, 84, 86, 87] {
            assert_eq!(shortcut(code, true, false), Some(Input::ShiftKey(code)));
            assert_eq!(shortcut(code, false, false), Some(Input::Key(code)));
            assert_eq!(shortcut(code, true, true), None);
        }
        assert_eq!(shortcut(78, false, true), Some(Input::New));
        assert_eq!(shortcut(68, true, false), Some(Input::ShiftKey(68)));
        assert_eq!(shortcut(68, true, true), None);
        for code in 48..=57 {
            assert_eq!(
                shortcut(code, false, true),
                Some(Input::SeekTenth((code - 48) as u8))
            );
            assert_eq!(shortcut(code, true, true), None);
        }
        assert_eq!(shortcut(98, false, true), Some(Input::Capture));
        assert_eq!(shortcut(98, true, true), None);
        assert_eq!(shortcut(98, false, false), Some(Input::Key(66)));
        assert_eq!(shortcut(110, false, true), Some(Input::New));
        assert_eq!(shortcut(110, true, true), None);
        assert_eq!(shortcut(110, false, false), Some(Input::Key(78)));
        assert_eq!(shortcut(113, false, false), Some(Input::Key(81)));
        assert_eq!(shortcut(113, true, false), Some(Input::ShiftKey(81)));
        assert_eq!(shortcut(113, false, true), None);
        assert_eq!(shortcut(122, false, true), Some(Input::Undo));
        assert_eq!(shortcut(121, false, true), Some(Input::Redo));
        assert_eq!(shortcut(115, false, true), None);
        assert_eq!(shortcut(0xff51, true, false), Some(Input::ShiftKey(37)));
        assert_eq!(shortcut(56, true, false), Some(Input::ShiftKey(56)));
        assert_eq!(shortcut(115, true, false), Some(Input::ShiftKey(83)));
    }
    #[test]
    fn close_requires_explicit_discard() {
        let mut prompt = ClosePrompt::default();
        assert!(!prompt.respond(0xffc9, 1));
        assert!(prompt.request(false));
        assert!(!prompt.request(true));
        assert!(!prompt.request(true));
        assert!(!prompt.respond(0xffc9, 0) && prompt.0);
        assert!(!prompt.respond(0xff1b, 0) && !prompt.0);
        assert!(!prompt.respond(0xffc9, 1));
        assert!(!prompt.request(true));
        for bit in [2, 3, 5, 6, 7, 8, 9, 10, 11, 12] {
            assert!(!prompt.respond(0xffc9, 1 | (1 << bit)) && prompt.0);
        }
        assert!(prompt.respond(0xffc9, 1 | 2 | 16));
        assert!(prompt.respond(0xffc9, 1));
    }
    #[test]
    fn studio_core_modifiers() {
        assert_eq!(studio_shortcut(0xff08, 1 | 32), None);
        assert_eq!(studio_shortcut(0xff08, 1 | 128), None);
        for state in 0u16..=255 {
            let modifiers = state & !(2 | 16);
            let expected = match modifiers {
                0 => Some(Input::Key(8)),
                1 => Some(Input::ShiftKey(8)),
                _ => None,
            };
            assert_eq!(studio_shortcut(0xff08, state), expected);
            assert_eq!(studio_shortcut(0xff08, state | 256), expected);
            assert_eq!(
                studio_shortcut(0xffff, state),
                matches!(modifiers, 0 | 1).then_some(Input::Key(46))
            );
            assert_eq!(
                studio_shortcut(110, state),
                match modifiers {
                    0 => Some(Input::Key(78)),
                    1 => Some(Input::ShiftKey(78)),
                    4 => Some(Input::New),
                    _ => None,
                }
            );
            assert_eq!(
                studio_shortcut(98, state),
                match modifiers {
                    0 => Some(Input::Key(66)),
                    1 => Some(Input::ShiftKey(66)),
                    4 => Some(Input::Capture),
                    _ => None,
                }
            );
        }
    }
    #[test]
    fn open_modifiers() {
        for mask in 0..8192 {
            let valid = mask & !(2 | 16) == 4;
            assert_eq!(studio_shortcut(111, mask) == Some(Input::Open), valid);
        }
        for sym in [0xff0d, 0xff8d] {
            assert_eq!(studio_shortcut(sym, 0), Some(Input::Key(13)));
            assert_eq!(studio_shortcut(sym, 4), None);
        }
        assert_eq!(studio_shortcut(111, 0), Some(Input::Key(79)));
    }
    #[test]
    fn capture_modifiers() {
        for mask in [4, 6, 20, 22] {
            assert_eq!(studio_shortcut(98, mask), Some(Input::Capture));
            for extra in [1, 8, 32, 64, 128, 256] {
                assert_eq!(studio_shortcut(98, mask | extra), None);
            }
        }
    }
    #[test]
    fn input_edges_and_repeat() {
        assert_eq!(
            click(1, 899, 539),
            Some(Input::Down(Point { x: 899, y: 539 }))
        );
        for (b, x, y) in [
            (1, 900, 0),
            (1, 0, 540),
            (1, -1, 1),
            (1, 0, -1),
            (3, 100, 100),
        ] {
            assert_eq!(click(b, x, y), None);
        }
        let mut held = [false; 256];
        assert_eq!(key(&mut held, 65, 32), Some(Input::Key(32)));
        assert_eq!(key(&mut held, 65, 32), None);
        held[65] = false;
        assert_eq!(key(&mut held, 65, 32), Some(Input::Key(32)));
        assert_eq!(key(&mut held, 27, 114), Some(Input::Key(82)));
        assert_eq!(key(&mut held, 28, 82), Some(Input::Key(82)));
        assert_eq!(key(&mut held, 32, 97), None);
        use vetorim_core::Arrow::*;
        for (i, arrow) in [Left, Up, Right, Down].into_iter().enumerate() {
            let sym = 0xff51 + i as u32;
            let code = 100 + i as u8;
            assert_eq!(key(&mut held, code, sym), Some(Input::Arrow(arrow)));
            assert_eq!(key(&mut held, code, sym), None);
            assert_eq!(shortcut(sym, false, false), Some(Input::Arrow(arrow)));
            assert_eq!(shortcut(sym, false, true), Some(Input::Resize(arrow)));
            assert_eq!(shortcut(sym, true, true), None);
        }
    }
}
