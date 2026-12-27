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

// Only embedded templates are checkout-dependent. Keep serialized scene data intact.
fn web_asset(source: &str) -> String {
    source.replace("\r\n", "\n")
}

fn prepare(scene: &Scene) -> Result<String, String> {
    let poses = scene.validated_poses()?;
    let data = serde_json::to_string(scene).map_err(|e| e.to_string())?;
    let mut contours =
        serde_json::json!({"star":Shape::Star.contour(),"diamond":Shape::Diamond.contour()});
    let paths: std::collections::BTreeMap<_, _> = scene
        .objects
        .iter()
        .enumerate()
        .filter_map(|(index, o)| {
            if let Shape::Path(path) = &o.shape
                && poses[index].is_empty()
            {
                Some((index, path.contour()))
            } else {
                None
            }
        })
        .collect();
    if !paths.is_empty() {
        contours["paths"] = serde_json::json!(paths);
    }
    let morphs: std::collections::BTreeMap<_, _> = poses
        .iter()
        .enumerate()
        .filter(|(_, bank)| !bank.is_empty())
        .map(|(i, bank)| (i, bank.iter().map(|p| p.contour()).collect::<Vec<_>>()))
        .collect();
    if !morphs.is_empty() {
        contours["morphs"] = serde_json::json!(morphs);
    }
    let lettering: std::collections::BTreeMap<_, _> = scene
        .objects
        .iter()
        .enumerate()
        .filter_map(|(index, o)| {
            if let Shape::Text(label) = &o.shape {
                Some((index, label.spans().collect::<Vec<_>>()))
            } else {
                None
            }
        })
        .collect();
    if !lettering.is_empty() {
        contours["lettering"] = serde_json::json!(lettering);
    }
    if !scene.text_inputs.is_empty() {
        let mut glyphs = std::collections::BTreeMap::new();
        for ch in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789+-".chars() {
            let label = crate::Lettering::try_from(ch.to_string())?;
            glyphs.insert(ch, label.spans().collect::<Vec<_>>());
        }
        contours["keyboard"] = serde_json::json!(glyphs);
    }
    let mut variants = std::collections::BTreeMap::new();
    for program in scene.objects.iter().filter_map(|o| o.code.as_ref()) {
        for op in program
            .instructions()
            .map(|(op, _)| op)
            .chain(program.otherwise().iter().map(|i| i.op))
        {
            if let vetorim_bytecode::Op::Label(slot) = op {
                let value = &program.literals()[usize::from(slot)];
                if !variants.contains_key(value) {
                    let label = crate::Lettering::try_from(value.clone())?;
                    variants.insert(value, label.spans().collect::<Vec<_>>());
                }
            }
        }
    }
    if !variants.is_empty() {
        contours["variants"] = serde_json::json!(variants);
    }
    // Keep authored data outside the HTML parser. No source code is embedded.
    let js = format!(
        "\"use strict\";\nconst scene = {data};\nconst contours = {contours};\n{}",
        web_asset(include_str!("player.js"))
    );
    Ok(js)
}

fn write_site(js: &str, out: &Path) -> Result<(), String> {
    fs::create_dir(out).map_err(|e| format!("Choose a new web directory: {e}"))?;
    for (name, contents) in [
        ("player.js", js),
        ("style.css", &web_asset(include_str!("style.css"))),
        ("index.html", &web_asset(include_str!("index.html"))),
    ] {
        File::create_new(out.join(name))
            .and_then(|mut f| f.write_all(contents.as_bytes()))
            .map_err(|e| format!("{name}: {e}"))?;
    }
    Ok(())
}

#[test]
fn web_assets_preserve_content_across_checkouts() {
    for source in [
        include_str!("index.html"),
        include_str!("style.css"),
        include_str!("player.js"),
    ] {
        let lf = source.replace("\r\n", "\n");
        assert_eq!(web_asset(&lf), lf);
        assert_eq!(web_asset(&lf.replace('\n', "\r\n")), lf);
    }
    assert_eq!(web_asset("a\r\n\nb\r\n"), "a\n\nb\n");
    assert_eq!(web_asset("x\ry\\r\\n"), "x\ry\\r\\n");
    assert_eq!(web_asset(""), "");
    assert_ne!(web_asset("a\r\n"), web_asset("a"));
}
