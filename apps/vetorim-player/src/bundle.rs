//! A native desktop folder pairs a copy of this Player with one validated scene.
use super::Scene;
use std::fs::{File, create_dir};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[cfg(windows)]
const PLAYER: &str = "Play.exe";
#[cfg(target_os = "linux")]
const PLAYER: &str = "Play";
const PROJECT: &str = "project.vplay";

fn bundled(exe: &Path) -> bool {
    exe.file_name().is_some_and(|name| {
        #[cfg(windows)]
        {
            name.eq_ignore_ascii_case(PLAYER)
        }
        #[cfg(target_os = "linux")]
        {
            name == PLAYER
        }
    })
}

pub fn default_scene(exe: &Path) -> Result<Option<Scene>, String> {
    if !bundled(exe) {
        return Ok(None);
    }
    let path = exe.with_file_name(PROJECT);
    Scene::read(&path)
        .map(Some)
        .map_err(|e| format!("{}: {e}", path.display()))
}

pub fn executable() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| e.to_string())
}

pub fn create(input: &Path, destination: &Path) -> Result<(), String> {
    if !input
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("vplay"))
    {
        return Err("Bundle a compiled .vplay file".into());
    }
    let scene = Scene::read(input)?;
    scene.validate()?;
    let mut data = Vec::new();
    scene.write_to(&mut data)?;
    let mut player = File::open(executable()?).map_err(|e| e.to_string())?;
    let expected = player.metadata().map_err(|e| e.to_string())?.len();
    create_dir(destination).map_err(|e| format!("Choose a new output folder: {e}"))?;
    let mut write = || -> io::Result<()> {
        let mut project = File::create_new(destination.join(PROJECT))?;
        project.write_all(&data)?;
        project.sync_all()?;
        let mut options = File::options();
        options.create_new(true).write(true);
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o755);
        }
        let mut output = options.open(destination.join(PLAYER))?;
        if io::copy(&mut player, &mut output)? != expected {
            return Err(io::Error::other("Incomplete Player copy"));
        }
        output.sync_all()?;
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::PermissionsExt;
            if output.metadata()?.permissions().mode() & 0o100 == 0 {
                return Err(io::Error::other("Owner execute permission unavailable"));
            }
        }
        Ok(())
    };
    write().map_err(|e| {
        format!(
            "Incomplete bundle in {}. Use a new folder to retry. {e}",
            destination.display()
        )
    })?;
    println!("Created {}", destination.join(PLAYER).display());
    Ok(())
}

#[test]
fn default_selection() {
    assert!(
        default_scene(Path::new("vetorim-player.exe"))
            .unwrap()
            .is_none()
    );
    assert!(bundled(Path::new(PLAYER)));
    #[cfg(windows)]
    assert!(bundled(Path::new("PLAY.EXE")));
    #[cfg(target_os = "linux")]
    for name in ["play", "PLAY", "Play.exe", "vetorim-player"] {
        assert!(!bundled(Path::new(name)));
    }
    assert!(!bundled(Path::new("Replay.exe")));
    assert!(default_scene(&Path::new("missing-folder").join(PLAYER)).is_err());
}
