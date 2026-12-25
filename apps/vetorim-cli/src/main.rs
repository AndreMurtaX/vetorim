use serde_json::{Value, json};
use std::path::Path;
use vetorim_format::Scene;

fn inspect(path: &Path) -> Result<Value, String> {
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
        layers.push(json!({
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
        }));
    }
    Ok(json!({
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
    }))
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [cmd, path] if cmd == "inspect" => {
            let report = inspect(Path::new(path))?;
            println!("{report}");
            Ok(())
        }
        [cmd, path] if cmd == "check" => {
            let s = Scene::read(path)?.compile(vetorim_compiler::compile)?;
            println!("OK: {} objects", s.objects.len());
            Ok(())
        }
        [cmd, path, out] if cmd == "build" => {
            Scene::read(path)?
                .compile(vetorim_compiler::compile)?
                .save_new(out)?;
            println!("Created {}", Path::new(out).display());
            Ok(())
        }
        _ => Err("Usage: vetorim-cli check scene.json | build scene.json scene.vplay | inspect <scene.json|scene.vplay>".into()),
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
