//! Cópias de emergência isoladas por sessão. Nunca grava no caminho de autoria.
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
        // Só a sessão proprietária elimina seus próprios temporários.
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
            // Depois do fechamento, elimina apenas os metadados desta sessão.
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
        Err("Nenhuma cópia válida de uma sessão interrompida deste projeto".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn root() -> PathBuf {
        std::env::temp_dir().join(format!("vetorim-{}-{}", std::process::id(), stamp()))
    }
    fn demo() -> Scene {
        Scene::parse(super::super::DEMO).unwrap()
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
