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
            .args(["build", "../../examples/bola.json"])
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
    for file in ["bola", "lago", "vazio"] {
        let scene = Scene::read(format!("../../examples/{file}.json")).unwrap();
        scene.compile(vetorim_compiler::compile).unwrap();
    }
}
