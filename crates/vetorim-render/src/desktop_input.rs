//! Shared stage coordinates and normalized shortcuts for X11 and AppKit.
use super::Input;
use vetorim_core::{HEIGHT, Point, WIDTH};

pub(super) fn click(button: u8, x: i16, y: i16) -> Option<Input> {
    let p = Point {
        x: x.into(),
        y: y.into(),
    };
    (button == 1 && (0..WIDTH).contains(&p.x) && (0..HEIGHT).contains(&p.y))
        .then_some(Input::Down(p))
}

#[derive(Default)]
pub(super) struct Pointer(Option<u8>);
impl Pointer {
    pub(super) fn press(
        &mut self,
        studio: bool,
        shift: bool,
        button: u8,
        x: i16,
        y: i16,
    ) -> Option<Input> {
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
        self.0 = Some(button);
        Some(input)
    }
    pub(super) fn motion(&self, x: i16, y: i16) -> Option<Input> {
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
    pub(super) fn release(&mut self, button: u8) -> Option<Input> {
        if self.0 == Some(button) {
            self.finish()
        } else {
            None
        }
    }
    pub(super) fn finish(&mut self) -> Option<Input> {
        self.0.take().map(|_| Input::Up)
    }
}

pub(super) fn shortcut(sym: u32, shift: bool, ctrl: bool) -> Option<Input> {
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
            37..=40 => {
                use vetorim_core::Arrow::*;
                let edge = [Left, Up, Right, Down][(k - 37) as usize];
                Some(if shift {
                    Input::AlignStage(edge)
                } else {
                    Input::Resize(edge)
                })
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
