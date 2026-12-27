//! Import a short sequence of equal-sized BMPs into self-contained frame groups.
use super::{Point, Scene, Studio, image};
use std::{
    io::Read,
    path::{Path, PathBuf},
};

pub(super) fn import(source: &Path, out: &Path, ms: u32, frames: &[PathBuf]) -> Result<(), String> {
    if !(2..=64).contains(&frames.len())
        || !(20..=60000).contains(&ms)
        || !out
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("json"))
    {
        return Err("Choose a new .json drawing, 20 to 60000 ms and 2 to 64 BMP frames".into());
    }
    let mut scene = Studio::new(Scene::read(source)?)?.source;
    let id = (1..)
        .map(|n| format!("video{n}"))
        .find(|id| {
            !scene
                .objects
                .iter()
                .any(|o| o.id == *id || o.id.starts_with(&format!("{id}Frame")))
        })
        .unwrap();
    let mut dimensions = None;
    for (number, path) in frames.iter().enumerate() {
        if !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("bmp"))
            || !path
                .symlink_metadata()
                .map_err(|e| e.to_string())?
                .is_file()
        {
            return Err("Each frame must be a regular .bmp file".into());
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let file = super::browser::open_regular(path)?;
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        file.take(image::LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        let mut layers = image::decode(&bytes, &scene.objects)?;
        // Compare the original dimensions, since distinct sizes may scale identically.
        let size = (
            i32::from_le_bytes(bytes[18..22].try_into().unwrap()),
            i32::from_le_bytes(bytes[22..26].try_into().unwrap()).abs(),
        );
        if dimensions.replace(size).is_some_and(|d| d != size) {
            return Err("Video frame dimensions differ".into());
        }
        if number == 0 {
            let mut root = layers[0].clone();
            root.id = id.clone();
            root.video_frame_ms = Some(ms);
            scene.objects.push(root);
        }
        if scene.objects.len() + layers.len() > 512 {
            return Err("Video exceeds the 512 object scene limit".into());
        }
        let name = format!("{id}Frame{}", number + 1);
        layers[0].id = name.clone();
        layers[0].parent = Some(id.clone());
        layers[0].pos = Point { x: 0, y: 0 };
        for (i, run) in layers.iter_mut().enumerate().skip(1) {
            run.id = format!("{name}Run{i}");
            run.parent = Some(name.clone());
        }
        scene.objects.extend(layers);
    }
    Studio::new(scene)?.source.save_new(out)?;
    println!("Imported {id} with {} frames", frames.len());
    Ok(())
}
