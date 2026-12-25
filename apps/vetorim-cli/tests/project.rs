use std::{fs, process::Command};
use vetorim_format::Scene;
#[test]
fn build_and_protect_existing_file() {
    let out = std::env::temp_dir().join(format!(
        "vetorim-{}-{}.vplay",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let build = || {
        Command::new(env!("CARGO_BIN_EXE_vetorim-cli"))
            .args(["build", "../../examples/ball.json"])
            .arg(&out)
            .output()
            .unwrap()
    };
    assert!(build().status.success());
    let scene = Scene::read(&out).unwrap();
    scene.validate().unwrap();
    assert!(scene.objects[0].on_click.is_none() && scene.objects[0].code.is_some());
    let data = fs::read(&out).unwrap();
    assert!(!build().status.success());
    assert_eq!(fs::read(&out).unwrap(), data);
    fs::remove_file(out).unwrap();
}
#[test]
fn validate_examples() {
    for file in ["ball", "lake", "empty", "fireflies", "balloon"] {
        let scene = Scene::read(format!("../../examples/{file}.json")).unwrap();
        scene.compile(vetorim_compiler::compile).unwrap();
    }
}

fn report(file: &std::path::Path) -> serde_json::Value {
    let before = fs::read(file).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_vetorim-cli"))
        .arg("inspect")
        .arg(file)
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result.stderr);
    assert_eq!(before, fs::read(file).unwrap());
    serde_json::from_slice(&result.stdout).unwrap()
}

#[test]
fn inspect_hierarchy_and_export() {
    use serde_json::json;
    let root = std::env::temp_dir().join(format!(
        "vetorim-inspect-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let input = root.join("Night sky 🌙.JSON");
    let export = root.join("Sky.VPLAY");
    let mut scene = json!({"version":1,"background":"#203040","objects":[
        {"id":"badge","parent":"box","shape":"star","color":"#FF9900","pos":{"x":5,"y":-2},"size":{"x":20,"y":10},
         "key":"left","on_click":"reverse ship; play ship"},
        {"id":"box","parent":"ship","shape":"rect","color":"#112233","pos":{"x":-3,"y":17},"size":{"x":50,"y":40}},
        {"id":"ship","shape":"ellipse","color":"#00AABB","pos":{"x":100,"y":150},"size":{"x":80,"y":80},
         "motion":{"delta":{"x":20,"y":50},"period_ms":500,"playing":false}}
    ]});
    fs::write(&input, scene.to_string()).unwrap();
    let actual = report(&input);
    assert!(
        Command::new(env!("CARGO_BIN_EXE_vetorim-cli"))
            .arg("build")
            .arg(&input)
            .arg(&export)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(actual, report(&export));
    assert_eq!(
        actual["counts"],
        json!({"layers":3,"animated":1,"collectibles":0,"instructions":2})
    );
    assert_eq!(
        actual["layers"][0],
        json!({"id":"badge","index":0,"parent":"box","shape":"star","color":"#FF9900",
        "local_pos":{"x":5,"y":-2},"world_pos":{"x":102,"y":165},"size":{"x":20,"y":10},"motion":null,"key":"left",
        "actions":[{"op":"reverse","target":"ship"},{"op":"play","target":"ship"}]})
    );
    assert_eq!(
        actual["layers"][2]["motion"],
        json!({"delta":{"x":20,"y":50},"period_ms":500,"playing":false,
        "waypoints":[],"weights":[1,1],"easing":"smooth"})
    );
    let reject = |name: &str, data: &[u8]| {
        let file = root.join(name);
        fs::write(&file, data).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_vetorim-cli"))
            .arg("inspect")
            .arg(&file)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty() && !result.stderr.is_empty());
        assert_eq!(fs::read(&file).unwrap(), data);
    };
    reject("wrong.txt", &fs::read(&input).unwrap());
    reject("broken.json", b"{");
    reject("compiled.json", &fs::read(&export).unwrap());
    reject("source.vplay", &fs::read(&input).unwrap());
    for (field, bad) in [
        ("shape", json!({"star":null})),
        ("key", json!({"left":null})),
    ] {
        let mut invalid = scene.clone();
        invalid["objects"][0][field] = bad;
        reject(&format!("{field}.json"), invalid.to_string().as_bytes());
    }
    let mut compiled: serde_json::Value =
        serde_json::from_slice(&fs::read(&export).unwrap()).unwrap();
    compiled["objects"][0]["code"]["then"][0]["op"] = json!({"play":null});
    reject("then.vplay", compiled.to_string().as_bytes());
    compiled["objects"][0]["code"]["then"][0]["op"] = json!("play");
    compiled["objects"][0]["code"]["op"] = json!({"reverse":null});
    reject("op.vplay", compiled.to_string().as_bytes());
    scene["objects"][2]["parent"] = json!("badge");
    reject("cycle.json", scene.to_string().as_bytes());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn inspect_empty() {
    let v = report(std::path::Path::new("../../examples/empty.json"));
    assert_eq!(
        v,
        serde_json::json!({"report_version":1,"scene_version":1,"background":"#182439",
        "time_limit_ms":null,"layers":[],"counts":{"layers":0,"animated":0,"collectibles":0,"instructions":0}})
    );
}
