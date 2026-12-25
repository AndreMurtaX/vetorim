use vetorim_engine::Engine;
use vetorim_format::Scene;
use vetorim_render::{Frame, Input};
fn run() -> Result<(), String> {
    let scene = match std::env::args_os().nth(1) {
        Some(path) => Scene::read(path)?,
        None => Scene::parse(include_bytes!("../../../examples/lago.vplay"))?,
    };
    let mut engine = Engine::new(scene)?;
    let mut paused = false;
    vetorim_render::run("Vetorim Player", move |inputs, ms| {
        for input in inputs {
            match input {
                Input::Down(p) => engine.click(*p),
                Input::Key(32) => paused = !paused,
                _ => {}
            }
        }
        if !paused {
            engine.advance(ms)
        }
        Frame {
            dirty: false,
            path: None,
            background: engine.background,
            figures: engine.frame(),
            selected: None,
            status: format!(
                "VETORIM   /   PLAYER      •      Espaço   {}      •      Clique nos objetos interativos",
                if paused { "Continuar" } else { "Pausar" }
            ),
        }
    })
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
