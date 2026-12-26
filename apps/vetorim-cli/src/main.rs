use serde_json::{Value, json};
use std::path::Path;
use vetorim_format::Scene;

fn export_project(project: &Path, out: &Path) -> Result<(), String> {
    let [drawing, script] =
        vetorim_format::project_files(project)?.ok_or("Export requires a .vproj directory")?;
    let scene = scripted(&drawing, &script)?;
    let source = project.canonicalize().map_err(|e| e.to_string())?;
    let name = out.file_name().ok_or("Choose a new export directory")?;
    #[cfg(windows)]
    {
        // A verbatim canonical parent disables normal Win32 component normalization.
        let text = name.to_string_lossy();
        let stem = text
            .split('.')
            .next()
            .unwrap_or_default()
            .trim_end()
            .to_ascii_uppercase();
        let device = matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|n| {
                matches!(
                    n,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        });
        if text.ends_with(['.', ' ']) || text.contains(':') || device {
            return Err("Choose an unambiguous Windows export directory name".into());
        }
    }
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = parent
        .canonicalize()
        .map_err(|e| format!("Choose an existing parent directory: {e}"))?;
    if parent.starts_with(&source) {
        return Err("Choose a destination outside the source project".into());
    }
    vetorim_format::web::export_pair(&scene, &parent.join(name))?;
    println!("Created {}", out.join("project.vplay").display());
    println!("Created {}", out.join("Web/index.html").display());
    Ok(())
}

fn export_web(scene: &Scene, out: &Path) -> Result<(), String> {
    vetorim_format::web::export(scene, out)?;
    println!("Created {}", out.join("index.html").display());
    Ok(())
}

fn load(path: &Path) -> Result<Scene, String> {
    if let Some([drawing, script]) = vetorim_format::project_files(path)? {
        return scripted(&drawing, &script);
    }
    let scene = match path.extension() {
        Some(ext) if ext.eq_ignore_ascii_case("json") => {
            Scene::read(path)?.compile(vetorim_compiler::compile)?
        }
        Some(ext) if ext.eq_ignore_ascii_case("vplay") => {
            let scene = Scene::read(path)?;
            scene.validate()?;
            scene
        }
        _ => return Err("Inspect a .json source or .vplay export".into()),
    };
    Ok(scene)
}

fn inspect(path: &Path) -> Result<Value, String> {
    let scene = load(path)?;
    // Validation bounds the hierarchy to 512 layers and rules out parent cycles.
    let parents = scene.parent_indices()?;
    let mut layers = Vec::with_capacity(scene.objects.len());
    let mut instructions = 0;
    let mut collectibles = 0;
    let mut animated = 0;
    for (index, o) in scene.objects.iter().enumerate() {
        let mut position = o.pos;
        let mut parent = parents[index];
        while let Some(i) = parent {
            position = position.offset(scene.objects[i].pos);
            parent = parents[i];
        }
        let mut actions = Vec::new();
        if let Some(program) = &o.code {
            collectibles += usize::from(program.is_collect());
            for (op, target) in program.instructions() {
                actions.push(json!({"op": op, "target": target}));
            }
        }
        instructions += actions.len();
        let motion = o.motion.as_ref().map(|m| {
            animated += 1;
            let weights: Vec<_> = (0..m.waypoints.len() + 2)
                .map(|leg| m.leg_weight(leg))
                .collect();
            json!({
                "period_ms": m.period_ms,
                "playing": m.playing,
                "easing": m.easing,
                "delta": m.delta,
                "waypoints": m.waypoints,
                "weights": weights
            })
        });
        let mut layer = json!({
            "index": index,
            "id": o.id,
            "parent": o.parent,
            "shape": o.shape,
            "color": o.color,
            "local_pos": o.pos,
            "world_pos": position,
            "size": o.size,
            "motion": motion,
            "key": o.key,
            "actions": actions
        });
        if let Some(program) = &o.code
            && let Some(id) = program.playing_target()
        {
            layer["branch"] = json!({"playing":id,"otherwise":program.otherwise()});
            instructions += program.otherwise().len();
        }
        if let Some(program) = &o.code
            && let Some(id) = program.flag_target()
        {
            layer["branch"] = json!({"flag":id,"otherwise":program.otherwise()});
            instructions += program.otherwise().len();
        }
        if let Some(program) = &o.code
            && let Some(terms) = program.expression()
        {
            layer["branch"] = json!({"expression":terms,"otherwise":program.otherwise()});
            instructions += program.otherwise().len();
        }
        layers.push(layer);
    }
    let mut report = json!({
        "report_version": 1,
        "scene_version": scene.version,
        "background": scene.background,
        "time_limit_ms": scene.time_limit_ms,
        "counts": {
            "layers": layers.len(),
            "animated": animated,
            "collectibles": collectibles,
            "instructions": instructions
        },
        "layers": layers
    });
    let counters = scene.controller_counters()?;
    if !counters.is_empty() {
        report["counters"] = json!(counters);
    }
    let flags = scene.controller_flags()?;
    if !flags.is_empty() {
        report["flags"] = json!(flags);
    }
    if let Some(goal) = scene.collection_goal {
        report["collection_goal"] = json!(goal);
    }
    if let Some(controls) = scene.collection_controls() {
        report["collection_controls"] = json!(controls);
    }
    Ok(report)
}

fn scripted(path: &Path, script: &Path) -> Result<Scene, String> {
    if vetorim_format::project_files(path)?.is_some() {
        return Err("A .vproj project already specifies its controller".into());
    }
    let scene = Scene::read(path)?;
    let text =
        vetorim_compiler::read_script(std::fs::File::open(script).map_err(|e| e.to_string())?)?;
    scene.link_script(|objects| {
        vetorim_compiler::compile_controller(
            &text,
            objects.iter().map(|o| (o.id.as_str(), o.motion.is_some())),
        )
        .map_err(|e| format!("{}:{e}", script.display()))
    })
}

fn source(path: &Path) -> Result<Scene, String> {
    match vetorim_format::project_files(path)? {
        Some([drawing, script]) => scripted(&drawing, &script),
        None => Scene::read(path)?.compile(vetorim_compiler::compile),
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    for (index, arg) in args.iter().enumerate() {
        if arg.as_encoded_bytes().starts_with(b"--")
            && !(index == 2 && arg == "--script" && args.len() >= 4)
        {
            return Err(
                "Unknown or incomplete option. Use --script behavior.vts before the output path."
                    .into(),
            );
        }
    }
    match args.as_slice() {
        [cmd, path, out] if cmd == "export" => export_project(Path::new(path), Path::new(out)),
        [cmd, path, out] if cmd == "web" => export_web(&load(Path::new(path))?,Path::new(out)),
        [cmd, path, flag, script, out] if cmd == "web" && flag == "--script" => {
            export_web(&scripted(Path::new(path),Path::new(script))?,Path::new(out))
        }
        [cmd, path, flag, script] if cmd == "check" && flag == "--script" => {
            let scene=scripted(Path::new(path),Path::new(script))?;
            println!("OK: {} objects, {} listeners",scene.objects.len(),scene.objects.iter().filter(|o|o.code.is_some()).count());
            Ok(())
        }
        [cmd, path, flag, script, out] if cmd == "build" && flag == "--script" => {
            scripted(Path::new(path),Path::new(script))?.save_new(out)?;
            println!("Created {}",Path::new(out).display());
            Ok(())
        }
        [cmd, path] if cmd == "inspect" => {
            let report = inspect(Path::new(path))?;
            println!("{report}");
            Ok(())
        }
        [cmd, path] if cmd == "check" => {
            let s = source(Path::new(path))?;
            println!("OK: {} objects", s.objects.len());
            Ok(())
        }
        [cmd, path, out] if cmd == "build" => {
            source(Path::new(path))?
                .save_new(out)?;
            println!("Created {}", Path::new(out).display());
            Ok(())
        }
        _ => Err("Use a .vproj directory in place of scene.json without --script. Usage: vetorim-cli export name.vproj new-directory | check scene.json [--script behavior.vts] | build scene.json [--script behavior.vts] scene.vplay | inspect <scene.json|scene.vplay> | web <scene.json|scene.vplay> [--script behavior.vts] new-directory".into()),
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
