//! Session-specific emergency snapshots never overwrite the source document.
use super::{Scene, load};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

fn error(e: std::io::Error) -> String {
    e.to_string()
}
fn stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}

struct Session {
    dir: PathBuf,
    lock: File,
    recent: Vec<PathBuf>,
    seq: u64,
}
impl Session {
    fn create(root: &Path, key: &str) -> Result<Self, String> {
        fs::create_dir_all(root).map_err(error)?;
        let dir = root.join(format!("{:039}-{}", stamp(), std::process::id()));
        fs::create_dir(&dir).map_err(error)?;
        let lock = File::create_new(dir.join("active")).map_err(error)?;
        lock.try_lock().map_err(|e| e.to_string())?;
        fs::write(dir.join("project"), key).map_err(error)?;
        Ok(Self {
            dir,
            lock,
            recent: vec![],
            seq: 0,
        })
    }
    fn write(&mut self, scene: &Scene) -> Result<(), String> {
        self.seq += 1;
        let name = format!("{:020}", self.seq);
        let temp = self.dir.join(format!("{name}.part"));
        let out = self.dir.join(format!("{name}.json"));
        let mut f = File::create_new(&temp).map_err(error)?;
        let result = scene
            .write_to(&mut f)
            .and_then(|_| f.sync_all().map_err(error));
        drop(f);
        if let Err(e) = result.and_then(|_| fs::rename(&temp, &out).map_err(error)) {
            let _ = fs::remove_file(&temp);
            return Err(e);
        }
        self.recent.push(out);
        if self.recent.len() > 2 {
            fs::remove_file(&self.recent[0]).map_err(error)?;
            self.recent.remove(0);
        }
        Ok(())
    }
    fn finish(&mut self) -> Result<(), String> {
        // Only the owning session cleans up its temporary files.
        let marker = self.dir.join("closed");
        if !marker.exists() {
            File::create_new(marker).map_err(error)?;
        }
        while let Some(p) = self.recent.last() {
            fs::remove_file(p).map_err(error)?;
            self.recent.pop();
        }
        self.lock.unlock().map_err(error)
    }
}

pub struct Backup {
    root: PathBuf,
    key: String,
    session: Option<Session>,
    last: Option<Scene>,
    wait: u64,
}
impl Backup {
    pub fn new(root: PathBuf, key: String) -> Self {
        Self {
            root,
            key,
            session: None,
            last: None,
            wait: 0,
        }
    }
    pub fn switch(&mut self, key: String) -> Result<(), String> {
        self.finish()?;
        self.key = key;
        Ok(())
    }
    pub fn current(&self, scene: &Scene) -> bool {
        self.last.as_ref() == Some(scene)
    }
    pub fn tick(&mut self, scene: &Scene, dirty: bool, ms: u64) -> Result<(), String> {
        if !dirty {
            return self.finish();
        }
        self.wait = self.wait.saturating_sub(ms);
        if self.wait != 0 || self.last.as_ref() == Some(scene) {
            return Ok(());
        }
        self.wait = 2000;
        if self.session.is_none() {
            self.session = Some(Session::create(&self.root, &self.key)?);
        }
        self.session.as_mut().unwrap().write(scene)?;
        self.last = Some(scene.clone());
        Ok(())
    }
    pub fn finish(&mut self) -> Result<(), String> {
        self.last = None;
        self.wait = 0;
        if let Some(mut session) = self.session.take() {
            session.finish()?;
            let dir = session.dir.clone();
            drop(session);
            // After closing, remove only this session’s metadata.
            for name in ["active", "project", "closed"] {
                fs::remove_file(dir.join(name)).map_err(error)?;
            }
            fs::remove_dir(dir).map_err(error)?;
        }
        Ok(())
    }
    pub fn recover(&self) -> Result<Scene, String> {
        let mut candidates = vec![];
        for entry in fs::read_dir(&self.root).map_err(error)?.flatten() {
            let dir = entry.path();
            if !entry.file_type().is_ok_and(|t| t.is_dir()) || dir.join("closed").exists() {
                continue;
            }
            let Ok(lock) = File::open(dir.join("active")) else {
                continue;
            };
            if lock.try_lock_shared().is_err() || dir.join("closed").exists() {
                continue;
            }
            if fs::read_to_string(dir.join("project")).ok().as_ref() != Some(&self.key) {
                continue;
            }
            for file in fs::read_dir(dir).map_err(error)?.flatten() {
                let path = file.path();
                if path.file_stem().and_then(|s| s.to_str()).is_some_and(|s| {
                    s.len() == 20
                        && s.bytes().all(|b| b.is_ascii_digit())
                        && s.parse::<u64>().is_ok_and(|n| n > 0)
                }) && path.extension().is_some_and(|ext| ext == "json")
                    && file.file_type().is_ok_and(|t| t.is_file())
                {
                    candidates.push((
                        file.metadata()
                            .and_then(|m| m.modified())
                            .unwrap_or(UNIX_EPOCH),
                        path,
                    ));
                }
            }
        }
        candidates.sort();
        for (_, path) in candidates.into_iter().rev() {
            if let Ok(scene) = Scene::read(&path)
                && load(&scene).is_ok()
            {
                return Ok(scene);
            }
        }
        Err("No valid snapshot from an interrupted session for this project".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn root() -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "vetorim-recovery-{}-{}-{}",
            std::process::id(),
            stamp(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        dir
    }
    fn demo() -> Scene {
        Scene::parse(super::super::DEMO).unwrap()
    }
    #[test]
    fn blank_project_lifecycle() {
        use super::super::{BLANK_KEY, Input, Studio};
        let dir = root();
        let mut backup = Backup::new(dir.clone(), "demo:lago".into());
        let mut s = Studio::new(demo()).unwrap();
        s.draft_dir = dir.clone();
        let closed = || panic!("New must never show a dialog");
        s.update(&[Input::Key(49)], 0);
        assert!(s.switch_document(Input::New, &mut backup, closed).is_err());
        s.update(&[Input::Undo], 0);
        s.recovered = true;
        assert!(s.switch_document(Input::New, &mut backup, closed).is_err());
        s.recovered = false;
        s.update(&[Input::Key(32)], 0);
        assert!(!s.switch_document(Input::New, &mut backup, closed).unwrap());
        assert!(s.preview && s.source == demo());
        s.update(&[Input::Key(32)], 0);
        s.selected = Some(0);
        let frame = s.update_with(&[Input::New, Input::Key(50)], 0, |s, cmd| {
            s.switch_document(cmd, &mut backup, closed)
        });
        assert!(!frame.dirty && frame.figures.is_empty() && frame.selected.is_none());
        assert!(s.undo.is_empty() && s.redo.is_empty() && backup.key == BLANK_KEY);
        let frame = s.update(&[Input::Key(86), Input::Key(65)], 0);
        assert!(frame.dirty);
        backup.tick(&s.source, true, 0).unwrap();
        drop(backup);
        assert!(
            Backup::new(dir.clone(), "demo:lago".into())
                .recover()
                .is_err()
        );
        let mut resumed = Backup::new(dir.clone(), BLANK_KEY.into());
        let mut restored = Studio::new(resumed.recover().unwrap()).unwrap();
        assert!(restored.source == s.source);
        assert!(!s.update(&[Input::Key(83)], 0).dirty);
        let path = dir.join("draft-1.json");
        restored
            .switch_document(Input::Open, &mut resumed, || Ok(Some(path)))
            .unwrap();
        assert!(restored.source == s.source);
        restored.save_in(&dir, true).unwrap();
        let export = Scene::read(dir.join("draft-1.vplay")).unwrap();
        assert!(export.objects[0].code.is_some());
        super::super::Engine::new(export).unwrap();
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn open_document_isolation() {
        use super::super::{Input, Studio, project_key};
        let dir = root();
        let source = dir.join("Blue Moon 🌙.JSON");
        let empty = include_bytes!("../../../examples/empty.json");
        fs::write(&source, empty).unwrap();
        let invalid = dir.join("bad.json");
        let wrong = dir.join("wrong.vplay");
        fs::write(&wrong, empty).unwrap();
        let mut s = Studio::new(demo()).unwrap();
        let mut backup = Backup::new(dir.clone(), "original".into());
        let closed = || panic!("Unexpected dialog");
        s.update(&[Input::Key(50)], 0);
        let draft = s.source.clone();
        backup.tick(&draft, true, 0).unwrap();
        assert!(s.switch_document(Input::Open, &mut backup, closed).is_err());
        assert!(s.source == draft);
        s.update(&[Input::Undo], 0);
        assert!(s.source == demo());
        s.recovered = true;
        assert!(s.switch_document(Input::Open, &mut backup, closed).is_err());
        s.recovered = false;
        s.update(&[Input::Key(32)], 0);
        assert!(!s.switch_document(Input::Open, &mut backup, closed).unwrap());
        s.update(&[Input::Key(32)], 0);
        s.selected = Some(0);
        assert!(
            !s.switch_document(Input::Open, &mut backup, || Ok(None))
                .unwrap()
        );
        assert!(
            s.switch_document(Input::Open, &mut backup, || Err("dialog".into()))
                .is_err()
        );
        assert!(
            s.switch_document(Input::Open, &mut backup, || Ok(Some(wrong)))
                .is_err()
        );
        for bytes in [
            &b"{"[..],
            &include_bytes!("../../../examples/orbit.vplay")[..],
        ] {
            fs::write(&invalid, bytes).unwrap();
            assert!(
                s.switch_document(Input::Open, &mut backup, || Ok(Some(invalid.clone())))
                    .is_err()
            );
        }
        assert!(s.source == demo() && s.selected == Some(0) && s.redo.len() == 1);
        assert!(backup.key == "original" && backup.current(&draft));
        let key = project_key(&source).unwrap();
        let frame = s.update_with(&[Input::Open, Input::Key(49)], 0, |s, cmd| {
            s.switch_document(cmd, &mut backup, || Ok(Some(source.clone())))
        });
        assert!(!frame.dirty && frame.figures.is_empty() && frame.selected.is_none());
        assert!(s.undo.is_empty() && s.redo.is_empty() && backup.key == key);
        s.update(&[Input::Key(88)], 0);
        backup.tick(&s.source, true, 0).unwrap();
        drop(backup);
        assert!(
            Backup::new(dir.clone(), "original".into())
                .recover()
                .is_err()
        );
        assert!(Backup::new(dir.clone(), key).recover().unwrap() == s.source);
        assert_eq!(fs::read(&source).unwrap(), empty);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn interruption_and_isolation() {
        let dir = root();
        let mut a = Backup::new(dir.clone(), "a".into());
        let b = Backup::new(dir.clone(), "b".into());
        let original = demo();
        let mut scene = original.clone();
        a.tick(&scene, true, 0).unwrap();
        assert!(a.recover().is_err());
        scene.objects.pop();
        a.tick(&scene, true, 2000).unwrap();
        scene.objects.pop();
        a.tick(&scene, true, 2000).unwrap();
        let files = &a.session.as_ref().unwrap().recent;
        assert_eq!(files.len(), 2);
        fs::write(&files[1], b"{").unwrap();
        original
            .save_new(files[1].with_file_name("extra.json"))
            .unwrap();
        drop(a);
        assert!(b.recover().is_err());
        let recovered = Backup::new(dir.clone(), "a".into()).recover().unwrap();
        assert_eq!(recovered.objects.len(), original.objects.len() - 1);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn save_or_discard_ends_session() {
        let dir = root();
        let mut a = Backup::new(dir.clone(), "a".into());
        a.tick(&demo(), true, 0).unwrap();
        a.tick(&demo(), false, 1).unwrap();
        assert!(a.recover().is_err());
        a.tick(&demo(), true, 0).unwrap();
        a.finish().unwrap();
        assert!(a.recover().is_err());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn oversized_failure_cleans_only_own_part() {
        let dir = root();
        let mut a = Backup::new(dir.clone(), "a".into());
        let mut scene = demo();
        a.tick(&scene, true, 0).unwrap();
        scene.background = "x".repeat(2_000_001);
        assert!(a.tick(&scene, true, 2000).is_err());
        a.finish().unwrap();
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        fs::remove_dir(&dir).unwrap();
    }
    #[test]
    fn failed_write_preserves_last_snapshot() {
        let dir = root();
        let mut a = Backup::new(dir.clone(), "a".into());
        let mut scene = demo();
        a.tick(&scene, true, 0).unwrap();
        let session = a.session.as_ref().unwrap();
        fs::write(session.dir.join(format!("{:020}.part", 2)), b"occupied").unwrap();
        scene.objects.pop();
        assert!(a.tick(&scene, true, 2000).is_err());
        drop(a);
        assert!(Backup::new(dir.clone(), "a".into()).recover().unwrap() == demo());
        fs::remove_dir_all(dir).unwrap();
    }
}
