use crate::{Scene, Shape};
use std::{
    fs::{self, File},
    io::Write,
    path::Path,
};

/// Write a Player program and a web page from one validated scene.
/// On an I/O failure, the caller must choose a new directory before retrying.
pub fn export_pair(scene: &Scene, out: &Path) -> Result<(), String> {
    let js = prepare(scene)?;
    let bytes = scene.encoded()?;
    fs::create_dir(out).map_err(|e| format!("Choose a new export directory: {e}"))?;
    let write = || {
        File::create_new(out.join("project.vplay"))
            .and_then(|mut file| file.write_all(&bytes))
            .map_err(|e| format!("project.vplay: {e}"))?;
        write_site(&js, &out.join("Web"))
    };
    write().map_err(|e| format!("Incomplete export in {}: {e}", out.display()))
}

pub fn export(scene: &Scene, out: &Path) -> Result<(), String> {
    write_site(&prepare(scene)?, out)
}

fn prepare(scene: &Scene) -> Result<String, String> {
    scene.validate()?;
    let data = serde_json::to_string(scene).map_err(|e| e.to_string())?;
    let mut contours =
        serde_json::json!({"star":Shape::Star.contour(),"diamond":Shape::Diamond.contour()});
    let paths: std::collections::BTreeMap<_, _> = scene
        .objects
        .iter()
        .enumerate()
        .filter_map(|(index, o)| {
            if let Shape::Path(path) = &o.shape {
                Some((index, path.contour()))
            } else {
                None
            }
        })
        .collect();
    if !paths.is_empty() {
        contours["paths"] = serde_json::json!(paths);
    }
    // Keep authored data outside the HTML parser. No source code is embedded.
    let js = format!(
        "\"use strict\";\nconst scene = {data};\nconst contours = {contours};\n{}",
        include_str!("player.js")
    );
    Ok(js)
}

fn write_site(js: &str, out: &Path) -> Result<(), String> {
    fs::create_dir(out).map_err(|e| format!("Choose a new web directory: {e}"))?;
    for (name, contents) in [
        ("player.js", js),
        ("style.css", include_str!("style.css")),
        ("index.html", include_str!("index.html")),
    ] {
        File::create_new(out.join(name))
            .and_then(|mut f| f.write_all(contents.as_bytes()))
            .map_err(|e| format!("{name}: {e}"))?;
    }
    Ok(())
}
