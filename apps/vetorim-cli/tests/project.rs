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

#[test]
fn external_controller() {
    let cli = || Command::new(env!("CARGO_BIN_EXE_vetorim-cli"));
    let path = std::env::temp_dir().join(format!(
        "vetorim-flight-{}-{}.vplay",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let args = [
        "../../examples/flight.json",
        "--script",
        "../../examples/flight.vts",
    ];
    let build = || cli().arg("build").args(args).arg(&path).output().unwrap();
    assert!(
        cli()
            .arg("check")
            .args(args)
            .output()
            .unwrap()
            .status
            .success()
    );
    for bad in [
        "../../examples/balloon.json",
        "../../examples/balloon.vplay",
        "../../examples/empty.json",
    ] {
        assert!(
            !cli()
                .args(["build", bad, args[1], args[2]])
                .arg(&path)
                .output()
                .unwrap()
                .status
                .success()
        );
        assert!(!path.exists());
    }
    assert!(build().status.success());
    let data = fs::read(&path).unwrap();
    let scene = Scene::parse(&data).unwrap();
    scene.validate().unwrap();
    assert!(scene.objects.iter().all(|o| o.on_click.is_none()));
    assert_eq!(report(&path)["counts"]["instructions"], 6);
    assert!(!build().status.success());
    assert_eq!(data, fs::read(&path).unwrap());
    fs::remove_file(path).unwrap();
}

#[test]
fn incomplete_script_option_never_becomes_a_destination() {
    let root = std::env::temp_dir().join(format!(
        "vetorim-options-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let scene = fs::canonicalize("../../examples/flight.json").unwrap();
    for option in ["--script", "--script=foo", "--scrip"] {
        let result = Command::new(env!("CARGO_BIN_EXE_vetorim-cli"))
            .current_dir(&root)
            .arg("build")
            .arg(&scene)
            .arg(option)
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(!root.join(option).exists());
    }
    let script = fs::canonicalize("../../examples/flight.vts").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_vetorim-cli"))
        .current_dir(&root)
        .arg("build")
        .arg(&scene)
        .arg("--script")
        .arg(script)
        .arg("--script")
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(!root.join("--script").exists());
    fs::remove_dir(root).unwrap();
}

#[test]
fn inspect_conditional_export() {
    let path = std::env::temp_dir().join(format!(
        "vetorim-mooring-{}-{}.vplay",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let result = Command::new(env!("CARGO_BIN_EXE_vetorim-cli"))
        .args([
            "build",
            "../../examples/flight.json",
            "--script",
            "../../examples/mooring.vts",
        ])
        .arg(&path)
        .output()
        .unwrap();
    assert!(result.status.success());
    let doc = report(&path);
    let layer = doc["layers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == "envelope")
        .unwrap();
    assert_eq!(layer["actions"][0]["op"], "pause");
    assert_eq!(layer["branch"]["playing"], "envelope");
    assert_eq!(layer["branch"]["otherwise"][1]["target"], "basket");
    assert_eq!(layer["branch"]["otherwise"][1]["op"], "play");
    assert_eq!(doc["counts"]["instructions"], 4);
    fs::remove_file(path).unwrap();
}

#[test]
fn combined_export_preserves_sources_and_existing_outputs() {
    use std::path::Path;
    let root = std::env::temp_dir().join(format!(
        "vetorim-pair-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let project = root.join("Paper sky.VPROJ");
    fs::create_dir(&project).unwrap();
    let drawing = project.join("scene.json");
    let script = project.join("controller.vts");
    let before = fs::read("../../examples/flight.json").unwrap();
    let code = fs::read("../../examples/flight.vts").unwrap();
    fs::write(&drawing, &before).unwrap();
    let export = |src: &Path, dest: &Path, extra: &[&str], ok: bool| {
        let result = Command::new(env!("CARGO_BIN_EXE_vetorim-cli"))
            .current_dir(&root)
            .arg("export")
            .arg(src)
            .arg(dest)
            .args(extra)
            .output()
            .unwrap();
        assert_eq!(
            result.status.code(),
            Some(if ok { 0 } else { 1 }),
            "{result:?}"
        );
        assert_eq!(result.stdout.is_empty(), !ok);
    };
    let dest = Path::new("Build 🌙");
    export(&project, dest, &[], false);
    fs::write(&script, b"invalid controller").unwrap();
    export(&project, dest, &[], false);
    fs::write(&script, &code).unwrap();
    export(&drawing, dest, &[], false);
    export(&project, dest, &["extra"], false);
    export(&project, dest, &["--script", "other.vts"], false);
    assert!(!root.join(dest).exists());
    let nested = project.join("nested");
    fs::create_dir(&nested).unwrap();
    for path in [
        project.join("out"),
        nested.join("out"),
        nested.join("../out"),
    ] {
        export(&project, &path, &[], false);
        assert!(!path.exists());
    }
    #[cfg(windows)]
    {
        let release = root.join("Release");
        fs::create_dir(&release).unwrap();
        fs::write(release.join("project.vplay"), b"prior").unwrap();
        let count = fs::read_dir(&root).unwrap().count();
        for bad in [
            "Release.",
            "Release ",
            "Other.",
            "Other ",
            "nul",
            "COM1.zip",
            "LPT²",
            "part:stream",
        ] {
            export(&project, Path::new(bad), &[], false);
            assert_eq!(fs::read_dir(&root).unwrap().count(), count);
        }
        assert_eq!(fs::read(release.join("project.vplay")).unwrap(), b"prior");
        assert_eq!(fs::read_dir(&release).unwrap().count(), 1);
    }
    let occupied = root.join("empty");
    fs::create_dir(&occupied).unwrap();
    export(&project, &occupied, &[], false);
    assert_eq!(fs::read_dir(occupied).unwrap().count(), 0);
    export(&project, dest, &[], true);
    let folder = root.join(dest);
    let program = folder.join("project.vplay");
    Scene::read(&program).unwrap().validate().unwrap();
    for name in ["index.html", "style.css", "player.js"] {
        assert!(!fs::read(folder.join("Web").join(name)).unwrap().is_empty());
    }
    fs::write(&program, b"keep").unwrap();
    export(&project, dest, &[], false);
    assert_eq!(fs::read(program).unwrap(), b"keep");
    assert_eq!(fs::read(drawing).unwrap(), before);
    assert_eq!(fs::read(script).unwrap(), code);
    fs::remove_dir_all(root).unwrap();
}
