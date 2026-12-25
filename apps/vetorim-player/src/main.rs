#[cfg(any(windows, target_os = "linux"))]
mod bundle;
mod replay;
use vetorim_engine::Engine;
use vetorim_format::Scene;
use vetorim_render::{Frame, Input};
fn default_scene() -> Result<Scene, String> {
    #[cfg(any(windows, target_os = "linux"))]
    if let Some(scene) = bundle::default_scene(&bundle::executable()?)? {
        return Ok(scene);
    }
    Scene::parse(include_bytes!("../../../examples/lake.vplay"))
}

fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1).peekable();
    #[cfg(any(windows, target_os = "linux"))]
    if args.peek().is_some_and(|s| s == "--bundle") {
        args.next();
        let usage = "Usage: vetorim-player --bundle scene.vplay new-folder";
        let source = args.next().ok_or(usage)?;
        let destination = args.next().ok_or(usage)?;
        if args.next().is_some() {
            return Err(usage.into());
        }
        return bundle::create(source.as_ref(), destination.as_ref());
    }
    if args.peek().is_some_and(|s| s == "--capture") {
        args.next();
        let usage = "Usage: vetorim-player --capture scene.vplay commands.replay new.bmp";
        let scene = args.next().ok_or(usage)?;
        let script = args.next().ok_or(usage)?;
        let output = args.next().ok_or(usage)?;
        if args.next().is_some() {
            return Err(usage.into());
        }
        return replay::capture(
            &mut Engine::new(Scene::read(scene)?)?,
            script.as_ref(),
            output.as_ref(),
        );
    }
    if args.peek().is_some_and(|s| s == "--replay") {
        args.next();
        let usage = "Usage: vetorim-player --replay game.vplay commands.replay";
        let path = args.next().ok_or(usage)?;
        let Some(replay) = args.next() else {
            #[cfg(any(windows, target_os = "linux"))]
            if let Some(scene) = bundle::default_scene(&bundle::executable()?)? {
                return replay::run(&mut Engine::new(scene)?, path.as_ref());
            }
            return Err(usage.into());
        };
        if args.next().is_some() {
            return Err(usage.into());
        }
        return replay::run(
            &mut Engine::new(Scene::read(path)?)?,
            std::path::Path::new(&replay),
        );
    }
    let scene = match args.next() {
        Some(path) => Scene::read(path)?,
        None => default_scene()?,
    };
    let mut engine = Engine::new(scene)?;
    let mut paused = false;
    vetorim_render::run("Vetorim Player", move |inputs, ms| {
        update(&mut engine, &mut paused, inputs, ms)
    })
}
fn update(engine: &mut Engine, paused: &mut bool, inputs: &[Input], ms: u64) -> Frame {
    // A deadline reached during the previous frame precedes newly delivered input.
    let timed = engine.remaining_ms().is_some();
    if timed && !*paused {
        engine.advance(ms);
    }
    for input in inputs {
        match input {
            Input::Down(p) if !*paused => engine.click(*p),
            Input::Arrow(key) if !*paused => engine.press(*key),
            Input::Key(82) => {
                engine.restart();
                *paused = false;
            }
            Input::Key(32) if !engine.finished() => *paused = !*paused,
            _ => {}
        }
    }
    // A resume or restart must not charge time from the preceding state.
    if !timed
        && !*paused
        && !inputs
            .iter()
            .any(|input| matches!(input, Input::Key(32 | 82)))
    {
        engine.advance(ms)
    }
    Frame {
        dirty: false,
        active_point: None,
        path: None,
        background: engine.background,
        figures: engine.frame(),
        selected: None,
        status: if let Some(label) = engine.game_status() {
            if engine.finished() {
                label
            } else {
                format!(
                    "{label}    •    Space   {}",
                    if *paused { "Resume" } else { "Pause" }
                )
            }
        } else {
            format!(
                "VETORIM   /   PLAYER      •      Space   {}      •      Click interactive objects",
                if *paused { "Resume" } else { "Pause" }
            )
        },
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}

#[test]
fn untimed_transport_does_not_consume_previous_interval() {
    let mut engine =
        Engine::new(Scene::parse(include_bytes!("../../../examples/fireflies.vplay")).unwrap())
            .unwrap();
    let mut paused = false;
    update(&mut engine, &mut paused, &[], 230);
    update(&mut engine, &mut paused, &[Input::Key(32)], 700);
    assert!(paused);
    update(&mut engine, &mut paused, &[Input::Key(32)], 900);
    assert_eq!(engine.elapsed_ms(), 230);
    update(&mut engine, &mut paused, &[], 120);
    assert_eq!(engine.elapsed_ms(), 350);
    update(&mut engine, &mut paused, &[Input::Key(82)], 900);
    assert_eq!(engine.elapsed_ms(), 0);
    update(
        &mut engine,
        &mut paused,
        &[Input::Key(32), Input::Key(32)],
        999,
    );
    assert!(!paused);
    assert_eq!(engine.elapsed_ms(), 0);
}

#[test]
fn pause_blocks_click_and_time() {
    let mut e =
        Engine::new(Scene::parse(include_bytes!("../../../examples/fireflies.vplay")).unwrap())
            .unwrap();
    let mut paused = false;
    let p = e.frame().iter().find(|f| f.rgb == 0xffcf43).unwrap().pos;
    let mut center = p;
    center.x += 23;
    center.y += 23;
    let before = e.game_status();
    update(
        &mut e,
        &mut paused,
        &[Input::Key(32), Input::Down(center)],
        2000,
    );
    assert_eq!(before, e.game_status());
    assert_eq!(e.score(), (0, 6));
    update(
        &mut e,
        &mut paused,
        &[Input::Key(32), Input::Down(center)],
        500,
    );
    assert_eq!(e.score(), (1, 6));
    update(&mut e, &mut paused, &[Input::Key(82)], 0);
    assert_eq!(before, e.game_status());
}

#[test]
fn deadline_precedes_input() {
    let mut scene = Scene::parse(include_bytes!("../../../examples/fireflies.vplay")).unwrap();
    scene.time_limit_ms = Some(125);
    let mut engine = Engine::new(scene).unwrap();
    let mut paused = false;
    let p = engine
        .frame()
        .iter()
        .find(|f| f.rgb == 0xffcf43)
        .unwrap()
        .pos;
    let f = update(
        &mut engine,
        &mut paused,
        &[
            Input::Down(p.offset(vetorim_format::Point { x: 23, y: 23 })),
            Input::Key(32),
        ],
        125,
    );
    assert!(engine.timed_out() && !paused && f.status.contains("Time up!"));
    assert_eq!(engine.score(), (0, 6));
    update(&mut engine, &mut paused, &[Input::Key(82)], 900);
    assert_eq!(engine.remaining_ms(), Some(125));
    update(&mut engine, &mut paused, &[Input::Key(32)], 124);
    update(&mut engine, &mut paused, &[Input::Key(32)], 999);
    assert_eq!(engine.remaining_ms(), Some(1));
    engine.advance(u64::MAX);
    assert_eq!(engine.elapsed_ms(), 125);
}
