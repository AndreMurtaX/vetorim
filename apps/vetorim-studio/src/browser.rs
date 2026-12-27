//! Keyboard source and color controls for the desktop status strip.
use super::{Arrow, Frame, Input, Studio, recovery::Backup};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn read_regular(path: &Path) -> Result<super::Scene, String> {
    super::Scene::read_from(open_regular(path)?)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(super) fn open_regular(path: &Path) -> Result<fs::File, String> {
    use std::os::unix::fs::OpenOptionsExt;
    // A file can be replaced between listing and confirming the selection.
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(path)
        .map_err(|e| e.to_string())?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("Choose a regular file".into());
    }
    Ok(file)
}

// Studio never changes its working directory. Resolve only one component
// relative to the kernel's current directory, never through its old pathname.
pub(super) fn confirm_launch(launch: &Path) -> Result<(), String> {
    if !std::env::current_dir().is_ok_and(|cwd| cwd == launch) {
        return Err("Launch directory changed. Restart Studio.".into());
    }
    Ok(())
}

pub(super) struct ColorEdit {
    target: super::PaintTarget,
    current: String,
    digits: String,
}

impl ColorEdit {
    pub(super) fn new(target: super::PaintTarget, current: &str) -> Self {
        Self {
            target,
            current: current.into(),
            digits: String::new(),
        }
    }
    pub(super) fn hint(&self) -> String {
        let target = self.target.label();
        let help = if self.digits.len() > 6 {
            "Too long. Backspace clears"
        } else if !self.digits.bytes().all(|c| c.is_ascii_hexdigit()) {
            "Use 0-9 or A-F. Backspace edit"
        } else {
            "RRGGBB  Enter OK  Backspace edit"
        };
        format!(
            "{target} {} > #{:_<6}  {help}  Esc cancel",
            self.current, self.digits
        )
    }
    // Return true only when the entire modal input batch should end.
    pub(super) fn consume(mut self, studio: &mut Studio, input: Input) -> bool {
        match input {
            Input::Key(27) => return true,
            Input::Key(13)
                if self.digits.len() == 6 && self.digits.bytes().all(|c| c.is_ascii_hexdigit()) =>
            {
                let target = self.target.label();
                studio.message = match self.target.apply(studio, &self.digits) {
                    Ok(()) => format!("{target}   #{}", self.digits),
                    Err(e) => e,
                };
                return true;
            }
            Input::Key(8) => {
                if self.digits.len() > 6 {
                    self.digits.clear();
                } else {
                    self.digits.pop();
                }
            }
            Input::Key(k @ (48..=57 | 65..=90)) | Input::ShiftKey(k @ (65..=90))
                if self.digits.len() < 7 =>
            {
                self.digits.push(k as u8 as char);
            }
            _ => {}
        }
        studio.color_edit = Some(self);
        false
    }
}

#[derive(Default)]
pub(super) struct Browser {
    entries: Vec<(String, PathBuf)>,
    index: usize,
}

impl Browser {
    fn scan(launch: &Path) -> Result<Self, String> {
        confirm_launch(launch)?;
        Self::list(Path::new("."))
    }

    fn list(dir: &Path) -> Result<Self, String> {
        let mut list = Self::default();
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
                || !entry.file_type().map_err(|e| e.to_string())?.is_file()
            {
                continue;
            }
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            if name.starts_with('.') {
                continue;
            }
            let label = name.escape_default().to_string();
            if label.len() > 72 {
                continue;
            }
            if list.entries.len() == 9999 {
                return Err("Too many JSON files. Start Studio with a source path.".into());
            }
            list.entries.push((label, path));
        }
        if list.entries.is_empty() {
            return Err("No visible JSON names fit here. Start Studio with a source path.".into());
        }
        list.entries.sort_unstable();
        Ok(list)
    }
    fn hint(&self) -> String {
        format!(
            "Open {}/{}  < >  Enter OK  Esc cancel  {}",
            self.index + 1,
            self.entries.len(),
            self.entries[self.index].0
        )
    }
    fn select(
        &mut self,
        studio: &mut Studio,
        backup: &mut Backup,
        inputs: &[Input],
    ) -> Result<(), String> {
        let len = self.entries.len();
        for input in inputs {
            match input {
                Input::Arrow(Arrow::Left | Arrow::Up) => self.index = (self.index + len - 1) % len,
                Input::Arrow(Arrow::Right | Arrow::Down) => self.index = (self.index + 1) % len,
                Input::Key(27) => {
                    *self = Self::default();
                    return Ok(());
                }
                Input::Key(13) => {
                    let (label, path) = self.entries.swap_remove(self.index);
                    *self = Self::default();
                    confirm_launch(&studio.draft_dir)?;
                    if !path.symlink_metadata().is_ok_and(|info| info.is_file()) {
                        return Err("Source unavailable. Press Ctrl+O to refresh.".into());
                    }
                    if studio.switch_document(Input::Open, backup, || Ok(Some(path)))? {
                        studio.message = format!("Opened {label}");
                    }
                    return Ok(());
                }
                _ => {}
            }
        }
        Ok(())
    }
    pub(super) fn update(
        &mut self,
        studio: &mut Studio,
        backup: &mut Backup,
        inputs: &[Input],
        ms: u64,
    ) -> Frame {
        studio.inline_colors = true;
        let mut batch = inputs;
        if !self.entries.is_empty() {
            if let Err(e) = self.select(studio, backup, inputs) {
                studio.message = e;
            }
            batch = &[];
        }
        let mut frame = studio.update_with(batch, ms, |s, cmd| {
            if cmd == Input::New {
                return s.switch_document(cmd, backup, || Ok(None));
            }
            match s.can_switch() {
                Ok(false) => return Ok(false),
                Err(e) => s.message = e,
                Ok(true) => match Self::scan(&s.draft_dir) {
                    Ok(list) => *self = list,
                    Err(e) => s.message = e,
                },
            }
            // Consume the rest of the batch even when the chooser cannot open.
            Ok(true)
        });
        if !self.entries.is_empty() {
            frame.status = self.hint();
        }
        frame
    }
}

#[test]
fn x11_labels_are_distinct_and_fit() {
    let dir = super::tests::capture_dir();
    for name in [
        "A🌙.JSON",
        "B Moon.json",
        &format!("{}.json", "n".repeat(67)),
    ] {
        fs::write(dir.join(name), b"{}").unwrap();
    }
    let mut list = Browser::list(&dir).unwrap();
    assert_eq!(list.entries.len(), 3);
    assert_eq!(list.entries[0].0, r"A\u{1f319}.JSON");
    let longest = list.entries.last().unwrap().clone();
    list.entries.resize(9999, longest);
    list.index = 9998;
    assert!(list.hint().is_ascii() && list.hint().len() <= 120);
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn linux_link_replacement_is_rejected() {
    let dir = super::tests::capture_dir();
    let target = dir.join("scene.json");
    let link = dir.join("link.json");
    fs::write(&target, super::EMPTY).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert_eq!(Browser::list(&dir).unwrap().entries.len(), 1);
    assert!(read_regular(&link).is_err());
    assert!(read_regular(&target).is_ok());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn inline_gradient_end() {
    use Input::{Key, ShiftKey};
    let mut s = Studio::new(super::Scene::parse(super::EMPTY).unwrap()).unwrap();
    s.inline_colors = true;
    s.handle(&Key(49)).unwrap();
    let original = s.source.clone();
    s.update(&[ShiftKey(73), Key(71), Key(13)], 0);
    assert!(
        s.color_edit
            .as_ref()
            .unwrap()
            .hint()
            .contains("Horizontal end")
    );
    s.update(&[Key(27)], 0);
    assert!(s.source == original);
    s.update(
        &[
            ShiftKey(73),
            Key(65),
            Key(66),
            Key(67),
            Key(48),
            Key(49),
            Key(50),
            Key(13),
        ],
        0,
    );
    assert_eq!(
        s.source.objects[0].gradient.as_ref().unwrap().end,
        "#ABC012"
    );
    assert!(s.color_edit.is_none());
}

#[test]
fn inline_rgb_controls() {
    use Input::{Key, New, Open, Redo, ShiftKey, Undo};
    let dir = super::tests::capture_dir();
    let mut backup = Backup::new(dir.join("backup"), "scene".into());
    let mut browser = Browser::default();
    let mut s = Studio::new(super::Scene::parse(super::EMPTY).unwrap()).unwrap();
    let mut send = |s: &mut Studio, inputs: &[Input]| browser.update(s, &mut backup, inputs, 0);
    let [fill, sky, ok, cancel, erase] = [73, 79, 13, 27, 8].map(Key);
    let before = s.source.clone();
    let f = send(&mut s, &[ShiftKey(73), Key(49)]);
    assert!(
        f.status.contains("Select a layer")
            && s.source == before
            && s.undo.is_empty()
            && s.redo.is_empty()
    );
    let f = send(&mut s, &[fill, Key(49)]);
    assert!(f.status.contains("Select a layer") && s.source.objects.is_empty());
    let invalid = send(
        &mut s,
        &[
            sky,
            Key(71),
            Key(48),
            Key(48),
            Key(48),
            Key(48),
            Key(48),
            ok,
        ],
    );
    assert!(!invalid.dirty && invalid.status.contains("Use 0-9"));
    send(&mut s, &[cancel]);
    let f = send(&mut s, &[sky, Key(48), Key(49), ok]);
    assert!(f.status.contains("#182439 > #01____") && !f.dirty);
    assert!(s.recovery_warning("failure").contains("Esc cancel"));
    send(
        &mut s,
        &[
            New,
            Open,
            Undo,
            Input::Down(super::Point { x: 80, y: 70 }),
            Key(50),
            Key(51),
            ShiftKey(68),
            Key(69),
            ok,
            Key(49),
        ],
    );
    assert_eq!(s.source.background, "#0123DE");
    assert_eq!(s.undo.len(), 1);
    assert!(s.source.objects.is_empty());
    send(&mut s, &[Key(50)]);
    let original = s.source.clone();
    let f = send(
        &mut s,
        &[
            fill,
            Key(65),
            Key(66),
            Key(67),
            Key(68),
            Key(69),
            Key(70),
            Key(48),
            ok,
        ],
    );
    assert!(f.status.contains("Too long") && s.source == original);
    send(
        &mut s,
        &[
            erase,
            Key(48),
            Key(48),
            Key(49),
            erase,
            Key(50),
            Key(65),
            Key(66),
            Key(70),
            ok,
            Undo,
        ],
    );
    assert_eq!(s.source.objects[0].color, "#002ABF");
    assert_eq!(s.undo.len(), 3);
    assert_eq!(s.selected, Some(0));
    let source = dir.join("color.json");
    let export = dir.join("color.vplay");
    s.save_to(&source, false).unwrap();
    s.save_to(&export, true).unwrap();
    assert!(super::Scene::read(source).unwrap() == s.source);
    let player = super::Engine::new(super::Scene::read(export).unwrap()).unwrap();
    assert_eq!(player.background, 0x0123de);
    assert_eq!(player.frame()[0].rgb, 0x002abf);
    send(&mut s, &[Undo, fill, Key(67), cancel, Key(49)]);
    assert!(s.source == original && s.redo.len() == 1);
    send(
        &mut s,
        &[
            sky,
            Key(48),
            Key(49),
            Key(50),
            Key(51),
            Key(68),
            Key(69),
            ok,
        ],
    );
    assert!(s.source == original && s.redo.len() == 1);
    send(&mut s, &[Redo, Key(32), fill, sky]);
    assert!(s.preview && s.color_edit.is_none());
    assert_eq!(s.source.objects[0].color, "#002ABF");
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(all(test, any(windows, target_os = "linux", target_os = "macos")))]
#[test]
#[ignore = "requires a graphics adapter"]
fn inline_rgb_export_pixels() {
    let dir = super::tests::capture_dir();
    let mut backup = Backup::new(dir.join("backup"), "color".into());
    let mut browser = Browser::default();
    let mut s = Studio::new(super::Scene::parse(super::EMPTY).unwrap()).unwrap();
    for keys in ["2I002ABF", "O0123DE"] {
        let mut events: Vec<_> = keys.bytes().map(|b| Input::Key(b.into())).collect();
        events.push(Input::Key(13));
        browser.update(&mut s, &mut backup, &events, 0);
    }
    let path = dir.join("stage.vplay");
    s.save_to(&path, true).unwrap();
    let engine = super::Engine::new(super::Scene::read(path).unwrap()).unwrap();
    let pixels = super::render_capture(&engine).unwrap();
    assert_eq!(&pixels[..4], &[0xde, 0x23, 0x01, 0xff]);
    let center = 4 * (270 * 900 + 450);
    assert_eq!(&pixels[center..center + 4], &[0xbf, 0x2a, 0, 0xff]);
    fs::remove_dir_all(dir).unwrap();
}
