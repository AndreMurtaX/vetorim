#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
mod bundle;
mod replay;
use vetorim_engine::Engine;
use vetorim_format::Scene;
use vetorim_render::{Frame, Input};
fn default_scene() -> Result<Scene, String> {
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    if let Some(scene) = bundle::default_scene(&bundle::executable()?)? {
        return Ok(scene);
    }
    Scene::parse(include_bytes!("../../../examples/lake.vplay"))
}

fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1).peekable();
    #[cfg(target_os = "macos")]
    if args.peek().is_some_and(|arg| arg == "--check-appkit") {
        if args.count() != 1 {
            return Err("Unexpected window check argument".into());
        }
        let mut engine = Engine::new(Scene::parse(include_bytes!(
            "../../../examples/lake.vplay"
        ))?)?;
        let mut paused = false;
        return vetorim_render::check_appkit(false, |inputs, ms| {
            update(&mut engine, &mut paused, inputs, ms)
        });
    }
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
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
    if args.peek().is_some_and(|s| s == "--svg") {
        args.next();
        let usage = "Usage: vetorim-player --svg scene.vplay commands.replay new.svg";
        let scene = args.next().ok_or(usage)?;
        let script = args.next().ok_or(usage)?;
        let output = args.next().ok_or(usage)?;
        if args.next().is_some() {
            return Err(usage.into());
        }
        return replay::svg(
            &mut Engine::new(Scene::read(scene)?)?,
            script.as_ref(),
            output.as_ref(),
        );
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
            #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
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
    #[cfg(windows)]
    let mut audio = vetorim_render::audio::Channel::default();
    vetorim_render::run("Vetorim Player", move |inputs, ms| {
        let frame = update(&mut engine, &mut paused, inputs, ms);
        #[cfg(windows)]
        audio.submit(engine.take_sound());
        frame
    })
}
fn update(engine: &mut Engine, paused: &mut bool, inputs: &[Input], ms: u64) -> Frame {
    let timed = engine.advance_before_input();
    if timed && !*paused {
        engine.advance(ms);
    }
    let mut transport = false;
    for input in inputs {
        match input {
            Input::Key(code) | Input::ShiftKey(code) if !*paused && engine.input_key(*code) => {}
            Input::Arrow(_) if engine.editing_text() => {}
            Input::Down(p) if !*paused => engine.click(*p),
            Input::Drag(p) if !*paused => engine.drag_slider(*p),
            Input::Up => engine.release_slider(),
            Input::Arrow(key) if !*paused => engine.press(*key),
            Input::Key(82) => {
                transport = true;
                engine.restart();
                *paused = false;
            }
            Input::Key(32) if !engine.finished() => {
                transport = true;
                *paused = !*paused;
            }
            _ => {}
        }
    }
    // A resume or restart must not charge time from the preceding state.
    if !timed && !*paused && !transport {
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
fn video_input_boundary() {
    let mut scene = Scene::parse(include_bytes!("../../../examples/scanline.json")).unwrap();
    let actions=br##"{"version":1,"background":"#000000","objects":[
        {"id":"video1","shape":"group","pos":{"x":0,"y":0},"size":{"x":100,"y":50},"color":"#ffffff","key":"right","code":{"op":"playvideo","target":"video1"}},
        {"id":"hold","shape":"rect","pos":{"x":110,"y":0},"size":{"x":100,"y":50},"color":"#ffffff","key":"left","code":{"op":"pausevideo","target":"video1"}}
    ]}"##;
    for control in Scene::parse(actions).unwrap().objects {
        let o = scene
            .objects
            .iter_mut()
            .find(|o| o.id == control.id)
            .unwrap();
        o.key = control.key;
        o.code = control.code;
    }
    let mut engine = Engine::new(scene).unwrap();
    let mut paused = false;
    update(
        &mut engine,
        &mut paused,
        &[Input::Arrow("right".parse().unwrap())],
        200,
    );
    assert_eq!(engine.visible("video1Frame1"), Some(true));
    update(&mut engine, &mut paused, &[], 199);
    update(
        &mut engine,
        &mut paused,
        &[Input::Arrow("left".parse().unwrap())],
        1,
    );
    update(&mut engine, &mut paused, &[], 200);
    assert_eq!(engine.visible("video1Frame2"), Some(true));
}
#[test]
fn audio_commands_survive_player_input() {
    let bytes=br##"{"version":1,"background":"#000000","objects":[
        {"id":"cue","shape":"rect","pos":{"x":0,"y":0},"size":{"x":100,"y":50},"color":"#ffffff","pcm8":[0,128,255],"code":{"op":"startsound","target":"cue"}},
        {"id":"end","shape":"rect","pos":{"x":110,"y":0},"size":{"x":100,"y":50},"color":"#ffffff","code":{"op":"stopsound","target":"cue"}}
    ]}"##;
    let mut engine = Engine::new(Scene::parse(bytes).unwrap()).unwrap();
    let mut paused = false;
    let click = |x| Input::Down(vetorim_format::Point { x, y: 20 });
    for _ in 0..2 {
        update(&mut engine, &mut paused, &[click(20)], 10);
        assert_eq!(engine.take_sound(), Some(&[0, 128, 255][..]));
    }
    update(&mut engine, &mut paused, &[click(20), click(120)], 10);
    assert_eq!(engine.take_sound(), Some(&[][..]));
    update(&mut engine, &mut paused, &[click(20), Input::Key(82)], 10);
    assert_eq!(engine.take_sound(), Some(&[][..]));
}
#[test]
fn input_shortcuts_preserve_elapsed_time() {
    let src=br##"{"version":1,"background":"#000000","text_inputs":[["field","caption"]],"objects":[
        {"id":"field","shape":"rect","pos":{"x":0,"y":0},"size":{"x":100,"y":50},"color":"#ffffff","code":{"op":"hide","target":"field"}},
        {"id":"caption","parent":"field","shape":{"text":"-"},"pos":{"x":0,"y":0},"size":{"x":80,"y":40},"color":"#000000"}
    ]}"##;
    let mut engine = Engine::new(Scene::parse(src).unwrap()).unwrap();
    let mut paused = false;
    update(
        &mut engine,
        &mut paused,
        &[
            Input::Down(vetorim_format::Point { x: 20, y: 20 }),
            Input::Key(82),
        ],
        100,
    );
    update(&mut engine, &mut paused, &[Input::Key(32)], 200);
    assert!(engine.editing_text() && !paused);
    assert_eq!(engine.elapsed_ms(), 300);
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
fn public_counter_keeps_timed_game_status() {
    let source = include_str!("../../../examples/fireflies.vplay").replacen(
        r#""op": "collect","#,
        r#""op": "collect", "counters":[{"name":"points","initial":25,"public":true},{"name":"secret","initial":2}],"#,
        1,
    );
    let mut scene = Scene::parse(source.as_bytes()).unwrap();
    scene.time_limit_ms = Some(125);
    let mut engine = Engine::new(scene).unwrap();
    let mut paused = false;
    let before = update(&mut engine, &mut paused, &[], 0).status;
    assert!(before.contains("0/6") && before.contains("points: 25") && !before.contains("secret"));
    let end = update(&mut engine, &mut paused, &[], 125).status;
    assert!(end.contains("Time up!") && end.contains("points: 25"));
    assert_eq!(
        update(&mut engine, &mut paused, &[Input::Key(82)], 0).status,
        before
    );
}

#[test]
fn scheduled_frame_precedes_gameplay_input() {
    let data=br##"{"version":1,"background":"#FFFFFF","objects":[
        {"id":"clock","shape":"rect","pos":{"x":0,"y":0},"size":{"x":10,"y":10},"color":"#000000",
        "code":{"every_ms":20,"op":"increment","target":"ticks","counters":[{"name":"ticks","initial":0,"public":true}]}},
        {"id":"resetter","key":"right","shape":"rect","pos":{"x":20,"y":0},"size":{"x":10,"y":10},"color":"#000000",
        "code":{"op":"zero","target":"ticks","counters":[{"name":"ticks","initial":0,"public":true}]}}
    ]}"##;
    let mut engine = Engine::new(Scene::parse(data).unwrap()).unwrap();
    let mut paused = false;
    update(&mut engine, &mut paused, &[], 19);
    let frame = update(
        &mut engine,
        &mut paused,
        &[Input::Arrow("right".parse().unwrap())],
        1,
    );
    assert!(frame.status.contains("ticks: 0"), "{}", frame.status);
    assert_eq!(engine.elapsed_ms(), 20);
    let next = update(&mut engine, &mut paused, &[Input::Key(32)], 20);
    assert!(next.status.contains("ticks: 1"));
    update(&mut engine, &mut paused, &[Input::Key(32)], 1000);
    assert_eq!(engine.elapsed_ms(), 40);
}

#[cfg(test)]
fn collection_engine() -> Engine {
    let data = br##"{"version":1,"background":"#FFFFFF","time_limit_ms":6000,"objects":[
        {"id":"peak1","key":"left","shape":"rect","pos":{"x":280,"y":340},"size":{"x":20,"y":20},"color":"#000000","code":{"op":"collect","target":"peak1"}},
        {"id":"peak3","shape":"rect","pos":{"x":690,"y":340},"size":{"x":20,"y":20},"color":"#000000","code":{"op":"collect","target":"peak3"}}
    ]}"##;
    Engine::new(Scene::parse(data).unwrap()).unwrap()
}

#[test]
#[cfg(windows)]
fn windows_slider_batch() {
    check_slider_batch(false);
}

#[test]
#[cfg(windows)]
fn windows_slider_batch_move() {
    check_slider_batch(true);
}

#[cfg(all(test, windows))]
fn check_slider_batch(interleave_move: bool) {
    let speed = ("speedKnob", "pace", 170);
    let light = ("lightKnob", "glow", 305);
    for (first, second) in [(speed, light), (light, speed)] {
        for release_first in [true, false] {
            let after_batch = if interleave_move && !release_first {
                60
            } else {
                70
            };
            let moved = if release_first { 100 } else { after_batch };
            let mut engine = slider_engine();
            let mut paused = false;
            let mut expected = [
                (20, 0),
                (50, 0),
                (50, 0),
                (50, 0),
                (50, 0),
                (50, after_batch),
                (50, moved),
                (50, moved),
                (50, moved),
                (0, moved),
                (0, 40),
            ]
            .into_iter()
            .enumerate();
            vetorim_render::exercise_slider_batch(
                first.2,
                second.2,
                release_first,
                interleave_move,
                |inputs| {
                    let (step, (a, b)) = expected.next().unwrap();
                    let down = Input::Down(vetorim_format::Point {
                        x: 550,
                        y: second.2,
                    });
                    match step {
                        2..=4 | 8 => assert!(inputs.is_empty()),
                        5 if release_first => assert_eq!(inputs, &[Input::Up, down]),
                        5 if interleave_move => assert_eq!(
                            inputs,
                            &[
                                down,
                                Input::Drag(vetorim_format::Point { x: 500, y: first.2 }),
                                Input::Up
                            ]
                        ),
                        5 => assert_eq!(inputs, &[down, Input::Up]),
                        6 if release_first => assert_eq!(
                            inputs,
                            &[Input::Drag(vetorim_format::Point { x: 700, y: first.2 })]
                        ),
                        6 => assert!(inputs.is_empty()),
                        7 => assert_eq!(inputs, &[Input::Up]),
                        _ => {}
                    }
                    let frame = update(&mut engine, &mut paused, inputs, 0);
                    let state = &engine;
                    for ((thumb, _, y), value) in [(first, a), (second, b)] {
                        assert_eq!(
                            state.active_position(thumb),
                            Some(vetorim_format::Point {
                                x: 180 + 5 * value,
                                y: y - 20
                            }),
                            "{thumb} at step {step}, release first={release_first}"
                        );
                    }
                    frame
                },
            )
            .unwrap();
            assert!(expected.next().is_none());
        }
    }
}

#[test]
#[cfg(windows)]
fn windows_slider_focus() {
    check_slider_focus(false);
}

#[test]
#[cfg(windows)]
fn windows_slider_focus_between_moves() {
    check_slider_focus(true);
}

#[cfg(all(test, windows))]
fn check_slider_focus(move_before_loss: bool) {
    let retained = if move_before_loss { 85 } else { 70 };
    let speed = ("speedKnob", "pace", 170);
    let light = ("lightKnob", "glow", 305);
    for (first, second) in [(speed, light), (light, speed)] {
        for late in [false, true] {
            let mut engine = slider_engine();
            let mut paused = false;
            let mut expected = [
                (20, 0),
                (50, 0),
                (50, 0),
                (50, 0),
                (50, 0),
                (50, retained),
                (50, retained),
                (50, retained),
                (50, 40),
                (50, 60),
                (50, 60),
                (50, 60),
                (0, 60),
            ]
            .into_iter()
            .enumerate();
            vetorim_render::exercise_slider_focus(
                first.2,
                second.2,
                late,
                move_before_loss,
                |inputs| {
                    let (step, (a, b)) = expected.next().unwrap();
                    match step {
                        2..=4 | 6 | 11 => assert!(inputs.is_empty()),
                        5 if move_before_loss => assert_eq!(
                            inputs,
                            &[
                                Input::Down(vetorim_format::Point {
                                    x: 550,
                                    y: second.2
                                }),
                                Input::Drag(vetorim_format::Point {
                                    x: 625,
                                    y: second.2
                                }),
                            ]
                        ),
                        5 => assert_eq!(
                            inputs,
                            &[Input::Down(vetorim_format::Point {
                                x: 550,
                                y: second.2
                            })]
                        ),
                        7 if !late => assert!(inputs.is_empty()),
                        7 | 10 => assert_eq!(inputs, &[Input::Up]),
                        8 => assert_eq!(
                            inputs,
                            &[Input::Down(vetorim_format::Point {
                                x: 400,
                                y: second.2
                            })]
                        ),
                        9 => assert_eq!(
                            inputs,
                            &[Input::Drag(vetorim_format::Point { x: 500, y: first.2 })]
                        ),
                        _ => {}
                    }
                    let frame = update(&mut engine, &mut paused, inputs, 0);
                    let state = &engine;
                    for ((thumb, _, y), value) in [(first, a), (second, b)] {
                        assert_eq!(
                            state.active_position(thumb),
                            Some(vetorim_format::Point {
                                x: 180 + 5 * value,
                                y: y - 20
                            }),
                            "{thumb} at step {step}, late={late}"
                        );
                    }
                    frame
                },
            )
            .unwrap();
            assert!(expected.next().is_none());
        }
    }
}

#[test]
#[cfg(windows)]
fn windows_slider_late_release() {
    let speed = ("speedKnob", "pace", 170);
    let light = ("lightKnob", "glow", 305);
    for (first, second) in [(speed, light), (light, speed)] {
        let mut engine = slider_engine();
        let mut paused = false;
        let mut expected = [
            (20, 0),
            (50, 0),
            (50, 0),
            (50, 0),
            (50, 0),
            (50, 70),
            (50, 100),
            (50, 100),
            (50, 100),
            (50, 100),
            (50, 100),
            (50, 40),
            (50, 60),
            (50, 60),
            (0, 60),
        ]
        .into_iter()
        .enumerate();
        vetorim_render::exercise_slider_late_release(first.2, second.2, |inputs| {
            let (step, (a, b)) = expected.next().unwrap();
            match step {
                2 | 3 | 4 | 8 | 10 => assert!(inputs.is_empty()),
                7 | 9 | 13 => assert_eq!(inputs, &[Input::Up]),
                6 | 12 => assert_eq!(
                    inputs,
                    &[Input::Drag(vetorim_format::Point {
                        x: if step == 6 { 700 } else { 500 },
                        y: first.2
                    })]
                ),
                _ => {}
            }
            let frame = update(&mut engine, &mut paused, inputs, 0);
            let state = &engine;
            for ((thumb, _, y), value) in [(first, a), (second, b)] {
                assert_eq!(
                    state.active_position(thumb),
                    Some(vetorim_format::Point {
                        x: 180 + 5 * value,
                        y: y - 20
                    }),
                    "{thumb} at step {step}"
                );
            }
            frame
        })
        .unwrap();
        assert!(expected.next().is_none());
    }
}

#[test]
#[cfg(windows)]
fn windows_slider_retransfer() {
    let speed = ("speedKnob", "pace", 170);
    let light = ("lightKnob", "glow", 305);
    for (first, second) in [(speed, light), (light, speed)] {
        for late in [[false, false], [false, true], [true, false], [true, true]] {
            let mut engine = slider_engine();
            let mut paused = false;
            let mut expected = [
                (20, 0),
                (50, 0),
                (50, 0),
                (50, 0),
                (50, 0),
                (50, 70),
                (50, 100),
                (50, 100),
                (50, 100),
                (50, 100),
                (40, 100),
                (60, 100),
                (60, 100),
                (60, 20),
                (0, 20),
            ]
            .into_iter()
            .enumerate();
            vetorim_render::exercise_slider_retransfer(first.2, second.2, late, |inputs| {
                let (step, (a, b)) = expected.next().unwrap();
                match step {
                    2 | 4 | 7 | 9 => assert!(inputs.is_empty()),
                    3 if !late[0] => assert!(inputs.is_empty()),
                    8 if !late[1] => assert!(inputs.is_empty()),
                    3 | 8 | 12 => assert_eq!(inputs, &[Input::Up]),
                    11 => assert_eq!(
                        inputs,
                        &[Input::Drag(vetorim_format::Point {
                            x: 500,
                            y: second.2
                        })]
                    ),
                    _ => {}
                }
                let frame = update(&mut engine, &mut paused, inputs, 0);
                let state = &engine;
                for ((thumb, _, y), value) in [(first, a), (second, b)] {
                    assert_eq!(
                        state.active_position(thumb),
                        Some(vetorim_format::Point {
                            x: 180 + 5 * value,
                            y: y - 20
                        }),
                        "{thumb} at step {step}, late releases={late:?}"
                    );
                }
                frame
            })
            .unwrap();
            assert!(expected.next().is_none());
        }
    }
}

#[test]
#[cfg(windows)]
fn windows_slider_switch() {
    let speed = ("speedKnob", "pace", 170);
    let light = ("lightKnob", "glow", 305);
    for (first, second) in [(speed, light), (light, speed)] {
        for late_release in [false, true] {
            let mut engine = slider_engine();
            let mut paused = false;
            let mut expected = [
                (20, 0),
                (50, 0),
                (50, 0),
                (50, 0),
                (50, 0),
                (50, 70),
                (50, 100),
                (50, 100),
                (0, 100),
            ]
            .into_iter()
            .enumerate();
            vetorim_render::exercise_slider_tracks(late_release, first.2, second.2, |inputs| {
                let (step, (a, b)) = expected.next().unwrap();
                match step {
                    2 | 4 => assert!(inputs.is_empty()),
                    3 if !late_release => assert!(inputs.is_empty()),
                    3 | 7 => assert_eq!(inputs, &[Input::Up]),
                    5 => assert_eq!(
                        inputs,
                        &[Input::Down(vetorim_format::Point {
                            x: 550,
                            y: second.2
                        })]
                    ),
                    6 => assert_eq!(
                        inputs,
                        &[Input::Drag(vetorim_format::Point { x: 700, y: first.2 })]
                    ),
                    _ => {}
                }
                let frame = update(&mut engine, &mut paused, inputs, 0);
                let state = &engine;
                for ((thumb, _, y), value) in [(first, a), (second, b)] {
                    assert_eq!(
                        state.active_position(thumb),
                        Some(vetorim_format::Point {
                            x: 180 + 5 * value,
                            y: y - 20
                        }),
                        "{thumb} at step {step}, late release={late_release}"
                    );
                }
                frame
            })
            .unwrap();
            assert!(expected.next().is_none());
        }
    }
}

#[cfg(all(test, windows))]
fn slider_engine() -> Engine {
    let data = br##"{"version":1,"background":"#FFFFFF","sliders":[["speed","speedKnob"],["light","lightKnob"]],"objects":[
 {"id":"speed","shape":"rect","pos":{"x":180,"y":150},"size":{"x":540,"y":40},"color":"#295066","code":{"op":"togglevisible","target":"lamp"}},
 {"id":"speedKnob","parent":"speed","shape":"ellipse","pos":{"x":0,"y":0},"size":{"x":40,"y":40},"color":"#66D9C2"},
 {"id":"light","shape":"rect","pos":{"x":180,"y":285},"size":{"x":540,"y":40},"color":"#295066","code":{"op":"togglevisible","target":"lamp"}},
 {"id":"lightKnob","parent":"light","shape":"ellipse","pos":{"x":0,"y":0},"size":{"x":40,"y":40},"color":"#F4A261"},
 {"id":"lamp","shape":"rect","pos":{"x":50,"y":50},"size":{"x":20,"y":20},"color":"#000000"}]}"##;
    Engine::new(Scene::parse(data).unwrap()).unwrap()
}

#[test]
#[cfg(windows)]
fn windows_slider_transfer() {
    let mut engine = slider_engine();
    let mut paused = false;
    for late_release in [false, true] {
        let mut positions = [280, 430, 430, 430, 430, 530, 680, 680, 180]
            .into_iter()
            .enumerate();
        vetorim_render::exercise_slider_transfer(late_release, |inputs| {
            let (step, x) = positions.next().unwrap();
            if matches!(step, 2 | 4) || (step == 3 && !late_release) {
                assert!(inputs.is_empty(), "Unexpected stage input: {inputs:?}");
            }
            if step == 7 || (step == 3 && late_release) {
                assert_eq!(inputs, &[Input::Up]);
            }
            let frame = update(&mut engine, &mut paused, inputs, 0);
            let state = &engine;
            assert_eq!(
                state.active_position("speedKnob"),
                Some(vetorim_format::Point { x, y: 150 }),
                "step {step}, inputs {inputs:?}"
            );

            frame
        })
        .unwrap();
        assert!(positions.next().is_none());
    }
}

#[test]
#[cfg(windows)]
fn windows_capture_loss() {
    let mut engine = collection_engine();
    let mut paused = false;
    let press = vetorim_format::Point { x: 290, y: 350 };
    let other = vetorim_format::Point { x: 700, y: 350 };
    let click = [Input::Down(other), Input::Up];
    for retry_ms in [0, 1] {
        let mut step = 0;
        vetorim_render::exercise_capture_loss(press, other, retry_ms, |inputs, ms| {
            match step {
                0 => assert_eq!(inputs, &[Input::Down(press)]),
                1 => assert!(inputs.is_empty(), "Capture loss must not inject a release"),
                2 | 3 => assert_eq!(inputs, &click),
                _ => unreachable!(),
            }
            let frame = update(&mut engine, &mut paused, inputs, ms);
            let state = &engine;
            let won = step >= 2 && retry_ms == 0;
            let expired = step >= 2 && retry_ms == 1;
            assert!(!paused);
            assert_eq!(state.elapsed_ms(), if expired { 6000 } else { 5999 });
            assert_eq!(state.remaining_ms(), Some(u64::from(!expired)));
            assert_eq!(state.timed_out(), expired);
            assert_eq!(state.won(), won);
            assert_eq!(state.score(), (1 + usize::from(won), 2));
            assert!(state.active_position("peak1").is_none());
            assert_eq!(state.active_position("peak3").is_none(), won);
            step += 1;
            frame
        })
        .unwrap();
        assert_eq!(step, 4);
        update(&mut engine, &mut paused, &[Input::Key(82)], 0);
        assert_eq!(engine.score(), (0, 2));
        assert_eq!(engine.remaining_ms(), Some(6000));
    }
}

#[test]
#[cfg(windows)]
fn windows_interrupted_click() {
    let mut engine = collection_engine();
    let mut paused = false;
    let press = vetorim_format::Point { x: 290, y: 350 };
    let other = vetorim_format::Point { x: 700, y: 350 };
    let click = [Input::Down(other), Input::Up];
    for partial in [false, true] {
        for release_away in [false, true] {
            for away_ms in [0, 1] {
                if partial {
                    update(&mut engine, &mut paused, &click, 0);
                }
                let mut step = 0;
                vetorim_render::exercise_interrupted_click(
                    press,
                    other,
                    release_away,
                    away_ms,
                    |inputs, ms| {
                        match step {
                            0 => assert_eq!(inputs, &[Input::Down(press)]),
                            2 if release_away => assert_eq!(inputs, &[Input::Up]),
                            4 if !release_away => assert_eq!(inputs, &[Input::Up]),
                            5 | 6 => assert_eq!(inputs, &click),
                            _ => assert!(inputs.is_empty()),
                        }
                        let frame = update(&mut engine, &mut paused, inputs, ms);
                        let state = &engine;
                        let won = partial || (step >= 5 && away_ms == 0);
                        let expired = !partial && step >= 1 && away_ms == 1;
                        assert!(!paused);
                        assert_eq!(state.elapsed_ms(), if expired { 6000 } else { 5999 });
                        assert_eq!(state.remaining_ms(), Some(u64::from(!expired)));
                        assert_eq!(state.timed_out(), expired);
                        assert_eq!(state.won(), won);
                        assert_eq!(
                            state.score(),
                            (1 + usize::from(won), 2),
                            "step={step}, away_ms={away_ms}"
                        );
                        assert!(state.active_position("peak1").is_none());
                        assert_eq!(state.active_position("peak3").is_none(), won);

                        step += 1;
                        frame
                    },
                )
                .unwrap();
                assert_eq!(step, 8);
                update(&mut engine, &mut paused, &[Input::Key(82)], 0);
                assert_eq!(engine.score(), (0, 2));
                assert_eq!(engine.remaining_ms(), Some(6000));
            }
        }
    }
}

#[test]
#[cfg(windows)]
fn windows_paused_focus_resume() {
    check_focus_resume(false);
}

#[test]
#[cfg(windows)]
fn windows_paused_focus_click() {
    check_focus_resume(true);
}

#[cfg(all(test, windows))]
fn check_focus_resume(pointer: bool) {
    let mut engine = collection_engine();
    let mut paused = false;
    let left = Input::Arrow("left".parse().unwrap());
    let click = [
        Input::Down(vetorim_format::Point { x: 700, y: 350 }),
        Input::Up,
    ];
    for partial in [false, true] {
        for retry_ms in [0, 1] {
            if partial {
                update(&mut engine, &mut paused, &click, 0);
            }
            let toggle = [Input::Key(32)];
            let point = vetorim_format::Point { x: 290, y: 350 };
            let mouse = [Input::Down(point), Input::Up];
            let keyboard = [left];
            let hit = if pointer { &mouse[..] } else { &keyboard[..] };
            let mut expected = [&toggle[..], &[], &[], &[], hit, &toggle, hit, hit]
                .into_iter()
                .enumerate();
            let mut dispatch = |inputs: &[Input], ms| {
                let (step, event) = expected.next().unwrap();
                assert_eq!(inputs, event);
                let frame = update(&mut engine, &mut paused, inputs, ms);
                let state = &engine;
                let collected = step >= 6 && retry_ms == 0;
                let won = partial && collected;
                let expired = !won && (step == 7 || (step == 6 && retry_ms == 1));
                assert_eq!(paused, step < 5);
                assert_eq!(state.elapsed_ms(), if expired { 6000 } else { 5999 });
                assert_eq!(state.remaining_ms(), Some(u64::from(!expired)));
                assert_eq!(state.timed_out(), expired);
                assert_eq!(state.won(), won);
                assert_eq!(
                    state.score(),
                    (usize::from(partial) + usize::from(collected), 2),
                    "step={step}, partial={partial}, retry_ms={retry_ms}"
                );
                assert_eq!(state.active_position("peak1").is_none(), collected);
                assert_eq!(state.active_position("peak3").is_none(), partial);

                frame
            };
            if pointer {
                vetorim_render::exercise_focus_click(32, retry_ms, point, &mut dispatch)
            } else {
                vetorim_render::exercise_focus_resume(32, retry_ms, &mut dispatch)
            }
            .unwrap();
            assert!(expected.next().is_none());
            update(&mut engine, &mut paused, &click, 1);
            assert_eq!(engine.won(), partial && retry_ms == 0);
            assert_eq!(
                engine.score(),
                (usize::from(partial) + usize::from(retry_ms == 0), 2)
            );
            update(&mut engine, &mut paused, &[Input::Key(82)], 0);
        }
    }
}

#[test]
#[cfg(windows)]
fn windows_paused_focus_restart() {
    let mut engine = collection_engine();
    let mut paused = false;
    let left = Input::Arrow("left".parse().unwrap());
    let click = [
        Input::Down(vetorim_format::Point { x: 700, y: 350 }),
        Input::Up,
    ];
    for partial in [false, true] {
        if partial {
            update(&mut engine, &mut paused, &click, 0);
        }
        let mut expected = [
            Some(Input::Key(32)),
            None,
            None,
            None,
            Some(left),
            Some(Input::Key(82)),
            None,
            Some(left),
        ]
        .into_iter()
        .enumerate();
        vetorim_render::exercise_focus_cycle(32, |inputs, ms| {
            let (step, event) = expected.next().unwrap();
            assert_eq!(inputs, event.as_slice());
            let frame = update(&mut engine, &mut paused, inputs, ms);
            let state = &engine;
            assert_eq!(paused, step < 5);
            assert!(!state.won() && !state.timed_out());
            if step < 5 {
                assert_eq!(state.elapsed_ms(), 5999);
                assert_eq!(state.remaining_ms(), Some(1));
                assert_eq!(state.score(), (usize::from(partial), 2));
                assert!(state.active_position("peak1").is_some());
                assert_eq!(state.active_position("peak3").is_none(), partial);
            } else {
                let elapsed = u64::from(step > 5);
                assert_eq!(state.elapsed_ms(), elapsed);
                assert_eq!(state.remaining_ms(), Some(6000 - elapsed));
                assert_eq!(state.score(), (usize::from(step == 7), 2));
                assert_eq!(state.active_position("peak1").is_none(), step == 7);
                assert!(state.active_position("peak3").is_some());
            }
            frame
        })
        .unwrap();
        assert!(expected.next().is_none());
        update(&mut engine, &mut paused, &click, 0);
        assert!(engine.won());
        update(&mut engine, &mut paused, &[Input::Key(82)], 0);
    }
}

#[test]
fn timed_paused_restart() {
    let mut engine = collection_engine();
    let mut paused = false;
    let key = [Input::Arrow("left".parse().unwrap())];
    let click = [
        Input::Down(vetorim_format::Point { x: 700, y: 350 }),
        Input::Up,
    ];
    let pause = [Input::Key(32)];
    let restart = [Input::Key(82)];
    for (pending, other, pending_peak1) in
        [(&key[..], &click[..], true), (&click[..], &key[..], false)]
    {
        for partial in [false, true] {
            for fresh in [false, true] {
                let before = if partial { other } else { &[] };
                update(&mut engine, &mut paused, &[before, &pause].concat(), 5999);
                update(&mut engine, &mut paused, pending, 8000);
                assert!(paused);
                let state = &engine;
                assert_eq!(state.elapsed_ms(), 5999);
                assert_eq!(state.remaining_ms(), Some(1));
                assert!(!state.won() && !state.timed_out());
                assert_eq!(state.score(), (usize::from(partial), 2));
                assert_eq!(
                    state.active_position("peak1").is_none(),
                    partial && !pending_peak1
                );
                assert_eq!(
                    state.active_position("peak3").is_none(),
                    partial && pending_peak1
                );
                // Only an explicit hit after R may score. Repeat the suppressed input just before R.
                let after = if fresh { other } else { &[] };
                update(
                    &mut engine,
                    &mut paused,
                    &[pending, &restart, after].concat(),
                    9000,
                );
                for ms in [0, 1] {
                    if ms == 1 {
                        update(&mut engine, &mut paused, &[], 1);
                    }
                    assert!(!paused);
                    let state = &engine;
                    assert_eq!(state.elapsed_ms(), ms);
                    assert_eq!(state.remaining_ms(), Some(6000 - ms));
                    assert!(!state.won() && !state.timed_out());
                    assert_eq!(
                        state.score(),
                        (usize::from(fresh), 2),
                        "pending Peak 1={pending_peak1}, partial={partial}, fresh={fresh}"
                    );
                    assert_eq!(
                        state.active_position("peak1").is_none(),
                        fresh && !pending_peak1
                    );
                    assert_eq!(
                        state.active_position("peak3").is_none(),
                        fresh && pending_peak1
                    );
                }
                // A new press or click on the suppressed target must still work.
                update(&mut engine, &mut paused, pending, 0);
                assert_eq!(engine.score(), (1 + usize::from(fresh), 2));
                assert_eq!(engine.won(), fresh);
                assert!(
                    engine
                        .active_position(if pending_peak1 { "peak1" } else { "peak3" })
                        .is_none()
                );
                update(&mut engine, &mut paused, other, 0);
                assert!(engine.won());
                assert_eq!(engine.score(), (2, 2));
                assert_eq!(engine.remaining_ms(), Some(5999));
                update(&mut engine, &mut paused, &restart, 0);
            }
        }
    }
}

#[test]
fn timed_interleaved_restart() {
    let mut engine = collection_engine();
    let mut paused = false;
    for x in [290, 700] {
        for key_first in [true, false] {
            let key = [Input::Arrow("left".parse().unwrap())];
            let click = [Input::Down(vetorim_format::Point { x, y: 350 }), Input::Up];
            let (first, second) = if key_first {
                (&key[..], &click[..])
            } else {
                (&click[..], &key[..])
            };
            let restart = [Input::Key(82)];
            let batch = [first, &restart, second].concat();
            let first_peak1 = key_first || x == 290;
            let second_peak1 = !key_first || x == 290;
            let other_click = [
                Input::Down(vetorim_format::Point { x: 700, y: 350 }),
                Input::Up,
            ];
            let other = if second_peak1 {
                &other_click[..]
            } else {
                &key[..]
            };
            for delta in [5999, 6000] {
                // Observe the old round separately because the batch erases it.
                update(&mut engine, &mut paused, first, delta);
                let live = delta == 5999;
                let state = &engine;
                assert_eq!(state.elapsed_ms(), delta);
                assert_eq!(state.timed_out(), !live);
                assert_eq!(state.score(), (usize::from(live), 2));
                assert_eq!(
                    state.active_position("peak1").is_none(),
                    live && first_peak1
                );
                assert_eq!(
                    state.active_position("peak3").is_none(),
                    live && !first_peak1
                );
                update(&mut engine, &mut paused, &restart, 0);
                for finish in [5999, 6000] {
                    update(&mut engine, &mut paused, &batch, delta);
                    // A duplicate hit one millisecond later must not expire the new round.
                    for ms in [0, 1] {
                        if ms == 1 {
                            update(&mut engine, &mut paused, second, 1);
                        }
                        assert!(!paused);
                        let state = &engine;
                        assert_eq!(state.elapsed_ms(), ms);
                        assert_eq!(state.remaining_ms(), Some(6000 - ms));
                        assert!(!state.timed_out() && !state.won());
                        assert_eq!(
                            state.score(),
                            (1, 2),
                            "x={x}, key first={key_first}, delta={delta}"
                        );
                        assert_eq!(state.active_position("peak1").is_none(), second_peak1);
                        assert_eq!(state.active_position("peak3").is_none(), !second_peak1);
                    }
                    let win = finish == 5999;
                    update(&mut engine, &mut paused, other, finish - 1);
                    for repeat in [false, true] {
                        if repeat {
                            update(&mut engine, &mut paused, other, 1);
                        }
                        let state = &engine;
                        assert_eq!(state.elapsed_ms(), finish);
                        assert_eq!(state.remaining_ms(), Some(6000 - finish));
                        assert_eq!(state.won(), win);
                        assert_eq!(state.timed_out(), !win);
                        assert_eq!(state.score(), (1 + usize::from(win), 2));
                        assert_eq!(
                            state.active_position("peak1").is_none(),
                            win || second_peak1
                        );
                        assert_eq!(
                            state.active_position("peak3").is_none(),
                            win || !second_peak1
                        );
                    }
                    update(&mut engine, &mut paused, &restart, 0);
                    assert_eq!(engine.score(), (0, 2));
                    assert_eq!(engine.remaining_ms(), Some(6000));
                }
            }
        }
    }
}

#[test]
fn timed_interleaved_pause() {
    let mut engine = collection_engine();
    let mut paused = false;
    for x in [290, 700] {
        for key_first in [true, false] {
            let key = [Input::Arrow("left".parse().unwrap())];
            let click = [Input::Down(vetorim_format::Point { x, y: 350 }), Input::Up];
            let (first, second) = if key_first {
                (&key[..], &click[..])
            } else {
                (&click[..], &key[..])
            };
            let pause = [Input::Key(32)];
            let batch = [first, &pause, second].concat();
            let first_peak1 = key_first || x == 290;
            for (delta, retry_ms) in [(5999, 0), (5999, 1), (6000, 0)] {
                let live = delta == 5999;
                let win = live && retry_ms == 0 && x == 700;
                // A held input and a bare resume must leave only the first hit.
                for (inputs, ms, frozen) in [
                    (&batch[..], delta, live),
                    (second, 8000, live),
                    (&pause[..], 9000, false),
                ] {
                    update(&mut engine, &mut paused, inputs, ms);
                    assert_eq!(paused, frozen);
                    let state = &engine;
                    assert_eq!(state.elapsed_ms(), delta);
                    assert_eq!(state.remaining_ms(), Some(6000 - delta));
                    assert_eq!(state.timed_out(), !live);
                    assert!(!state.won());
                    assert_eq!(state.score(), (usize::from(live), 2));
                    assert_eq!(
                        state.active_position("peak1").is_none(),
                        live && first_peak1
                    );
                    assert_eq!(
                        state.active_position("peak3").is_none(),
                        live && !first_peak1
                    );
                }
                update(&mut engine, &mut paused, second, retry_ms);
                assert_eq!(engine.won(), win);
                assert_eq!(engine.timed_out(), !live || retry_ms == 1);
                assert_eq!(engine.remaining_ms(), Some(6000 - delta - retry_ms));
                assert_eq!(engine.score(), (usize::from(live) + usize::from(win), 2));
                // Try both targets again as the last millisecond expires.
                update(
                    &mut engine,
                    &mut paused,
                    &[
                        key[0],
                        Input::Down(vetorim_format::Point { x: 700, y: 350 }),
                        Input::Up,
                    ],
                    1,
                );
                let state = &engine;
                assert_eq!(state.timed_out(), !win);
                assert_eq!(state.won(), win);
                assert_eq!(state.remaining_ms(), Some(u64::from(win)));
                assert_eq!(state.score(), (usize::from(live) + usize::from(win), 2));
                assert_eq!(
                    state.active_position("peak1").is_none(),
                    win || live && first_peak1
                );
                assert_eq!(
                    state.active_position("peak3").is_none(),
                    win || live && !first_peak1
                );

                update(&mut engine, &mut paused, &[Input::Key(82)], 0);
                assert!(!paused);
                assert_eq!(engine.score(), (0, 2));
                assert_eq!(engine.remaining_ms(), Some(6000));
            }
        }
    }
}

#[test]
fn timed_paused_collection() {
    let mut engine = collection_engine();
    let mut paused = false;
    for x in [290, 700] {
        for key_first in [true, false] {
            let batch = |toggle| {
                let key = Input::Arrow("left".parse().unwrap());
                let down = Input::Down(vetorim_format::Point { x, y: 350 });
                let mut inputs = if key_first {
                    vec![key, down, Input::Up]
                } else {
                    vec![down, Input::Up, key]
                };
                if toggle {
                    inputs.insert(0, Input::Key(32));
                }
                inputs
            };
            // A resume alone must not replay either suppressed input.
            update(&mut engine, &mut paused, &batch(true), 5999);
            update(&mut engine, &mut paused, &[Input::Key(32)], 8000);
            assert!(!paused);
            assert_eq!(engine.score(), (0, 2));
            assert_eq!(engine.remaining_ms(), Some(1));
            update(&mut engine, &mut paused, &[Input::Key(82)], 0);
            let win = x == 700;
            // Pause before both inputs, hold, then resume before both.
            for (delta, toggle, frozen) in
                [(5999, true, true), (8000, false, true), (9000, true, false)]
            {
                update(&mut engine, &mut paused, &batch(toggle), delta);
                assert_eq!(paused, frozen);
                assert_eq!(engine.elapsed_ms(), 5999);
                assert_eq!(engine.remaining_ms(), Some(1));
                assert!(!engine.timed_out());
                assert_eq!(engine.won(), !frozen && win);
                let expected = if frozen {
                    0
                } else if win {
                    2
                } else {
                    1
                };
                assert_eq!(engine.score(), (expected, 2));
                assert_eq!(engine.active_position("peak1").is_some(), frozen);
                assert_eq!(engine.active_position("peak3").is_some(), frozen || !win);
            }
            update(
                &mut engine,
                &mut paused,
                &[
                    Input::Arrow("left".parse().unwrap()),
                    Input::Down(vetorim_format::Point { x: 700, y: 350 }),
                    Input::Up,
                ],
                1,
            );
            assert_eq!(engine.timed_out(), !win);
            assert_eq!(engine.won(), win);
            assert_eq!(engine.remaining_ms(), Some(u64::from(win)));
            assert_eq!(engine.score(), (if win { 2 } else { 1 }, 2));
            update(&mut engine, &mut paused, &[Input::Key(82)], 0);
            assert!(!paused);
            assert_eq!(engine.score(), (0, 2));
            assert_eq!(engine.remaining_ms(), Some(6000));
        }
    }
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
    // A desktop restore delivers a zero-time update before the next live tick.
    update(&mut engine, &mut paused, &[], 0);
    assert!(!paused && !engine.finished() && engine.remaining_ms() == Some(1));
    update(&mut engine, &mut paused, &[], 1);
    assert!(engine.timed_out());
    engine.advance(u64::MAX);
    assert_eq!(engine.elapsed_ms(), 125);
}
