//! Main-thread AppKit presentation. AppKit owns the displayed bitmap.
use super::{WindowMode, stage_point};
use crate::{Frame, FrameClock, Input, desktop_input::Pointer, gpu::Offscreen, guides};
use objc2::{
    AnyThread, DefinedClass, MainThreadOnly, define_class, msg_send,
    rc::{Retained, autoreleasepool},
    runtime::ProtocolObject,
};
use objc2_app_kit::*;
use objc2_foundation::{
    MainThreadMarker, NSDate, NSDefaultRunLoopMode, NSObject, NSObjectProtocol, NSPoint, NSRect,
    NSSize, NSString,
};
use std::{
    cell::Cell,
    time::{Duration, Instant},
};
use vetorim_core::{HEIGHT, WIDTH};

define_class!(
    // SAFETY: main-thread NSObject with no custom destructor.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Cell<bool>]
    struct CloseGate;
    unsafe impl NSObjectProtocol for CloseGate {}
    // SAFETY: both delegate callbacks defer close decisions to the main loop.
    unsafe impl NSApplicationDelegate for CloseGate {
        #[unsafe(method(applicationShouldTerminate:))]
        fn request_quit(&self, _: &NSApplication) -> NSApplicationTerminateReply {
            self.ivars().set(true);
            NSApplicationTerminateReply::TerminateCancel
        }
    }
    unsafe impl NSWindowDelegate for CloseGate {
        // SAFETY: matches the NSWindowDelegate callback signature.
        #[unsafe(method(windowShouldClose:))]
        fn request_close(&self, _: &NSWindow) -> bool {
            self.ivars().set(true);
            false
        }
    }
);

fn image(pixels: &[u8]) -> Result<Retained<NSImage>, String> {
    let row = WIDTH as usize * 4;
    if pixels.len() != row * HEIGHT as usize {
        return Err("Invalid stage size".into());
    }
    // SAFETY: null planes request AppKit-owned storage for exactly this RGBA layout.
    let rep=unsafe {NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
        NSBitmapImageRep::alloc(),std::ptr::null_mut(),WIDTH as isize,HEIGHT as isize,8,4,true,false,NSDeviceRGBColorSpace,row as isize,32)
    }.ok_or("Could not allocate the stage bitmap")?;
    let data = rep.bitmapData();
    if data.is_null() || rep.bytesPerRow() != row as isize {
        return Err("Invalid AppKit bitmap layout".into());
    }
    for (i, src) in pixels.as_chunks::<4>().0.iter().enumerate() {
        // SAFETY: the fresh bitmap has HEIGHT rows of WIDTH four-byte pixels.
        // Write each pixel once without reading uninitialized AppKit storage.
        unsafe {
            data.cast::<[u8; 4]>()
                .add(i)
                .write([src[2], src[1], src[0], 255]);
        }
    }
    let image = NSImage::initWithSize(NSImage::alloc(), NSSize::new(WIDTH.into(), HEIGHT.into()));
    image.addRepresentation(&rep);
    Ok(image)
}

pub(crate) fn run(
    title: &str,
    mode: WindowMode,
    check: bool,
    mut update: impl FnMut(&[Input], u64) -> Frame,
) -> Result<(), String> {
    let studio = mode == WindowMode::Studio;
    let mtm = MainThreadMarker::new().ok_or("AppKit requires the main thread")?;
    let mut gpu = Offscreen::new()?;
    let app = NSApplication::sharedApplication(mtm);
    if !app.setActivationPolicy(if check {
        NSApplicationActivationPolicy::Accessory
    } else {
        NSApplicationActivationPolicy::Regular
    }) {
        return Err("Could not set the AppKit activation policy".into());
    }
    app.finishLaunching();
    let rect = |y, h| NSRect::new(NSPoint::new(0., y), NSSize::new(WIDTH.into(), h));
    // SAFETY: a fixed content rect on the main thread, retained by Rust until exit.
    let win = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            rect(0., f64::from(HEIGHT) + 32.),
            NSWindowStyleMask::Titled
                | NSWindowStyleMask::Closable
                | NSWindowStyleMask::Miniaturizable,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { win.setReleasedWhenClosed(false) };
    let gate = CloseGate::alloc(mtm).set_ivars(Cell::new(false));
    // SAFETY: CloseGate inherits NSObject's designated initializer.
    let gate: Retained<CloseGate> = unsafe { msg_send![super(gate), init] };
    app.setDelegate(Some(ProtocolObject::from_ref(&*gate)));
    win.setDelegate(Some(ProtocolObject::from_ref(&*gate)));
    win.setTitle(&NSString::from_str(title));
    let content = win.contentView().ok_or("Missing AppKit content view")?;
    let view = NSImageView::initWithFrame(NSImageView::alloc(mtm), rect(32., HEIGHT.into()));
    let label = NSTextField::labelWithString(&NSString::from_str(""), mtm);
    label.setFrame(rect(4., 24.));
    content.addSubview(&view);
    content.addSubview(&label);
    if check {
        let frame = update(&[], 0);
        let stage = gpu.stage(frame.background, &frame.figures)?;
        let mut buffer = Vec::new();
        let pixels = guides::compose(stage, &frame, &mut buffer);
        view.setImage(Some(&*image(pixels)?));
        label.setStringValue(&NSString::from_str(&frame.status));
        if win.isVisible()
            || frame.figures.is_empty()
            || frame.status.is_empty()
            || label.stringValue().to_string() != frame.status
            || view
                .image()
                .is_none_or(|img| img.size() != NSSize::new(WIDTH.into(), HEIGHT.into()))
        {
            return Err("AppKit hidden stage verification failed".into());
        }
        win.performClose(None);
        if !gate.ivars().get() || win.isVisible() {
            return Err("AppKit close delegate verification failed".into());
        }
        app.setDelegate(None);
        win.setDelegate(None);
        win.close();
        println!(
            "Hidden AppKit passed: {}",
            if studio {
                "vetorim-studio"
            } else {
                "vetorim-player"
            }
        );
        return Ok(());
    }
    win.center();
    win.makeKeyAndOrderFront(None);
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
    let mut clock = FrameClock::new(Instant::now());
    let mut pointer = Pointer::default();
    let mut scratch = Vec::new();
    let mut prompt = false;
    let mut previous = Vec::new();
    loop {
        let start = Instant::now();
        let done = autoreleasepool(|_| -> Result<bool, String> {
            let mut inputs = Vec::new();
            let mut interrupted = false;
            for _ in 0..256 {
                let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
                    NSEventMask::Any,
                    Some(&NSDate::distantPast()),
                    unsafe { NSDefaultRunLoopMode },
                    true,
                ) else {
                    break;
                };
                let kind = event.r#type();
                let flags = event.modifierFlags();
                let shift = flags.contains(NSEventModifierFlags::Shift);
                let cmd = flags.contains(NSEventModifierFlags::Command);
                let ctrl = flags.contains(NSEventModifierFlags::Control);
                let option = flags.contains(NSEventModifierFlags::Option);
                if kind == NSEventType::KeyDown && win.isKeyWindow() {
                    if event.isARepeat() || option || (ctrl && cmd) {
                        continue;
                    }
                    let text = event
                        // AppKit's charactersIgnoringModifiers retains Shift. Resolve
                        // the base character before routing Shift+digit commands.
                        .charactersByApplyingModifiers(NSEventModifierFlags::empty())
                        .or_else(|| event.charactersIgnoringModifiers())
                        .map(|s| s.to_string())
                        .unwrap_or_default();
                    if cmd && !shift && matches!(text.as_str(), "w" | "q") {
                        gate.ivars().set(true);
                        continue;
                    }
                    if prompt {
                        if !cmd && !ctrl && !shift && text == "\u{1b}" {
                            prompt = false;
                            interrupted = true
                        }
                        if !cmd && !ctrl && shift && text == "\u{f70f}" {
                            return Ok(true);
                        }
                    } else if let Some(c) =
                        text.chars().next().filter(|_| text.chars().count() == 1)
                    {
                        inputs.extend(mode.key(c, shift, cmd || ctrl));
                    }
                    continue;
                }
                if !prompt
                    && event.windowNumber() == win.windowNumber()
                    && matches!(
                        kind,
                        NSEventType::LeftMouseDown
                            | NSEventType::RightMouseDown
                            | NSEventType::LeftMouseDragged
                            | NSEventType::RightMouseDragged
                            | NSEventType::LeftMouseUp
                            | NSEventType::RightMouseUp
                    )
                {
                    let pos = event.locationInWindow();
                    let (x, y) = stage_point(pos.x, pos.y);
                    inputs.extend(match kind {
                        NSEventType::LeftMouseDown => pointer.press(studio, shift, 1, x, y),
                        NSEventType::RightMouseDown => pointer.press(studio, shift, 3, x, y),
                        NSEventType::LeftMouseUp => pointer.release(1),
                        NSEventType::RightMouseUp => pointer.release(3),
                        _ => pointer.motion(x, y),
                    });
                }
                let before = win.isMiniaturized();
                app.sendEvent(&event);
                interrupted |= before != win.isMiniaturized();
                if !win.isKeyWindow() {
                    inputs.extend(pointer.finish());
                }
            }
            let close = gate.ivars().replace(false);
            if close {
                inputs.extend(pointer.finish());
            }
            let hidden = win.isMiniaturized() || !win.isVisible();
            let ms = clock.tick(Instant::now(), hidden, interrupted || prompt || close);
            if hidden && !close && inputs.is_empty() {
                return Ok(false);
            }
            let frame = update(&inputs, ms);
            if close {
                if !frame.dirty {
                    return Ok(true);
                }
                if win.isMiniaturized() {
                    win.deminiaturize(None);
                }
                win.makeKeyAndOrderFront(None);
                prompt = true;
            }
            let status = if prompt {
                "Unsaved changes  |  Esc to keep editing  |  Shift+F12 to discard and close"
            } else {
                &frame.status
            };
            label.setStringValue(&NSString::from_str(status));
            let stage = gpu.stage(frame.background, &frame.figures)?;
            let pixels = guides::compose(stage, &frame, &mut scratch);
            if pixels != previous {
                view.setImage(Some(&*image(pixels)?));
                previous.clear();
                previous.extend_from_slice(pixels);
            }
            app.updateWindows();
            Ok(false)
        })?;
        if done {
            app.setDelegate(None);
            win.setDelegate(None);
            win.close();
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(16).saturating_sub(start.elapsed()));
    }
}
