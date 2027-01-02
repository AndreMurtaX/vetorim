//! Translate AppKit function characters to shared desktop symbols.
use super::{Input, desktop_input::shortcut};
#[cfg(target_os = "macos")]
pub(super) mod host;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum WindowMode {
    Player,
    Studio,
    Preview3D,
}

impl WindowMode {
    pub(super) fn standard(studio: bool) -> Self {
        if studio { Self::Studio } else { Self::Player }
    }

    pub(super) fn key(self, c: char, shift: bool, modified: bool) -> Option<Input> {
        // A menu-free 3D preview needs history without enabling editor commands.
        if self == Self::Preview3D && modified {
            return match (c.to_ascii_lowercase(), shift) {
                ('z', false) => Some(Input::Undo),
                ('z', true) | ('y', false) => Some(Input::Redo),
                _ => None,
            };
        }
        command(c, self == Self::Studio, shift, modified)
    }
}

fn command(c: char, studio: bool, shift: bool, control: bool) -> Option<Input> {
    let sym = match c as u32 {
        8 | 127 => 0xff08,
        9 | 25 => 0xff09,
        3 | 13 => 0xff0d,
        27 => 0xff1b,
        0xf700 => 0xff52,
        0xf701 => 0xff54,
        0xf702 => 0xff51,
        0xf703 => 0xff53,
        0xf704..=0xf70f => c as u32 - 0xf704 + 0xffbe,
        0xf728 => 0xffff,
        0xf729 => 0xff50,
        0xf72b => 0xff57,
        0xf72c => 0xff55,
        0xf72d => 0xff56,
        32..=126 => c as u32,
        _ => return None,
    };
    if !studio
        && (control
            || !matches!(sym, 32|48..=57|65..=90|97..=122|0xff08|0xff0d|0xff1b|0xff51..=0xff54))
    {
        return None;
    }
    shortcut(sym, studio && shift, control)
}

fn stage_point(x: f64, y: f64) -> (i16, i16) {
    (
        x.floor() as i16,
        (f64::from(vetorim_core::HEIGHT) + 32.0 - y).floor() as i16,
    )
}

#[test]
fn mac_keys_and_stage_edges() {
    use vetorim_core::Arrow;
    assert_eq!(
        command('\u{f702}', false, false, false),
        Some(Input::Arrow(Arrow::Left))
    );
    assert_eq!(command('b', true, false, true), Some(Input::Capture));
    assert_eq!(command('b', false, false, true), None);
    assert_eq!(command('b', true, true, true), None);
    assert_eq!(
        command('\u{f702}', true, true, true),
        Some(Input::AlignStage(Arrow::Left))
    );
    assert_eq!(command('\u{f702}', false, true, true), None);
    assert_eq!(command('\u{7f}', true, false, false), Some(Input::Key(8)));
    for digit in '4'..='9' {
        assert_eq!(
            command(digit, true, true, false),
            Some(Input::ShiftKey(digit as u32))
        );
    }
    assert_eq!(stage_point(899.9, 32.1), (899, 539));
    assert_eq!(stage_point(0., 572.), (0, 0));
    assert_eq!(stage_point(-0.1, 31.), (-1, 541));
}

#[test]
fn preview_history_is_scoped_to_the_3d_window() {
    let preview = WindowMode::Preview3D;
    assert_eq!(preview.key('z', false, true), Some(Input::Undo));
    assert_eq!(preview.key('Z', true, true), Some(Input::Redo));
    assert_eq!(preview.key('y', false, true), Some(Input::Redo));
    assert_eq!(preview.key('y', true, true), None);
    assert_eq!(preview.key('z', false, false), Some(Input::Key(90)));
    assert_eq!(preview.key('x', false, false), Some(Input::Key(88)));
    assert_eq!(preview.key('b', false, true), None);
    assert_eq!(preview.key('s', false, true), None);
    assert_eq!(preview.key('\u{1b}', false, false), Some(Input::Key(27)));
    assert_eq!(WindowMode::standard(false).key('z', false, true), None);
    assert_eq!(
        WindowMode::standard(true).key('b', false, true),
        Some(Input::Capture)
    );
}
