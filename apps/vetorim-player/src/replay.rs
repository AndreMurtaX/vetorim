//! Headless playback uses the same input handler as the window.
use super::{Engine, Input, update};
use std::{io::Read, path::Path};
use vetorim_format::Point;

pub fn run(engine: &mut Engine, path: &Path) -> Result<(), String> {
    play(engine, &read_script(path)?)
}

fn read_script(path: &Path) -> Result<String, String> {
    let mut script = String::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(65537).read_to_string(&mut script))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(script)
}

#[derive(Default)]
struct Pixels {
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    gpu: Option<vetorim_render::gpu::Offscreen>,
    frame: Option<Vec<u8>>,
    rendered: usize,
}
impl Pixels {
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    fn render(&mut self, engine: &Engine) -> Result<Vec<u8>, String> {
        if self.gpu.is_none() {
            let gpu = vetorim_render::gpu::Offscreen::new()?;
            eprintln!(
                "Pixel checks: {} {:?} {:?}",
                gpu.adapter.name, gpu.adapter.device_type, gpu.adapter.backend
            );
            self.gpu = Some(gpu);
        }
        self.gpu
            .as_mut()
            .unwrap()
            .draw(engine.background, &engine.frame())
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    fn render(&mut self, _: &Engine) -> Result<Vec<u8>, String> {
        Err("Pixel assertions require a wgpu adapter on Windows, Linux or macOS".into())
    }
    fn current(&mut self, engine: &Engine) -> Result<&[u8], String> {
        if self.frame.is_none() {
            if self.rendered >= 64 {
                return Err("maximum 64 rendered frames per replay".into());
            }
            let pixels = self.render(engine)?;
            if pixels.len() != 900 * 540 * 4 {
                return Err("unexpected stage buffer size".into());
            }
            self.frame = Some(pixels);
            self.rendered += 1;
        }
        Ok(self.frame.as_deref().unwrap())
    }
    fn sample(&mut self, engine: &Engine, x: u32, y: u32) -> Result<u32, String> {
        if x >= 900 || y >= 540 {
            return Err("pixel outside the stage".into());
        }
        let bytes = self.current(engine)?;
        let i = ((y * 900 + x) * 4) as usize;
        Ok(u32::from_be_bytes([
            0,
            bytes[i + 2],
            bytes[i + 1],
            bytes[i],
        ]))
    }
}

fn play(engine: &mut Engine, script: &str) -> Result<(), String> {
    let checks = execute(engine, script, &mut Pixels::default())?;
    println!("Replay passed: {checks} assertions");
    Ok(())
}

pub fn svg(engine: &mut Engine, path: &Path, output: &Path) -> Result<(), String> {
    let checks = execute(engine, &read_script(path)?, &mut Pixels::default())?;
    vetorim_render::svg::write_new(output, engine.background, &engine.frame())?;
    println!("Saved {} after {checks} assertions", output.display());
    Ok(())
}

pub fn capture(engine: &mut Engine, path: &Path, output: &Path) -> Result<(), String> {
    if !cfg!(any(windows, target_os = "linux", target_os = "macos")) {
        return Err("Frame capture requires Windows, Linux or macOS with a wgpu adapter".into());
    }
    vetorim_render::bitmap::validate(output)?;
    let mut pixels = Pixels::default();
    let checks = execute(engine, &read_script(path)?, &mut pixels)?;
    vetorim_render::bitmap::write_new(output, pixels.current(engine)?)?;
    println!("Captured {} after {checks} assertions", output.display());
    Ok(())
}

fn execute(engine: &mut Engine, script: &str, pixels: &mut Pixels) -> Result<usize, String> {
    if script.len() > 65536 {
        return Err("Replay exceeds 64 KiB".into());
    }
    let mut paused = false;
    let mut checks = 0;
    for (idx, line) in script.lines().enumerate() {
        let fields = line
            .split('#')
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>();
        let error = |msg: &str| format!("Replay line {}: {msg}", idx + 1);
        let number = |value: &str| {
            value
                .parse::<u32>()
                .map_err(|_| error("expected a non-negative integer"))
        };
        if matches!(
            fields.first(),
            Some(
                &("advance"
                    | "click"
                    | "drag"
                    | "space"
                    | "restart"
                    | "press"
                    | "type"
                    | "backspace"
                    | "submit"
                    | "escape")
            )
        ) {
            pixels.frame = None;
        }
        match fields.as_slice() {
            ["pixel", x, y, hex] => {
                let (x, y) = (number(x)?, number(y)?);
                let expected = vetorim_format::rgb(&format!("#{hex}"))
                    .map_err(|_| error("expected six hex digits RRGGBB"))?;
                let actual = pixels.sample(engine, x, y).map_err(|e| error(&e))?;
                if actual != expected {
                    return Err(error(&format!(
                        "pixel ({x}, {y}): expected {expected:06X}, got {actual:06X}"
                    )));
                }
                checks += 1;
            }
            [] => continue,
            ["advance", ms] => {
                update(engine, &mut paused, &[], number(ms)? as u64);
            }
            ["type", text] => {
                if !engine.editing_text()
                    || !text
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
                {
                    return Err(error(
                        "Expected a focused field and uppercase text, digits or underscores for spaces",
                    ));
                }
                for b in text.bytes() {
                    update(
                        engine,
                        &mut paused,
                        &[Input::Key(if b == b'_' { 32 } else { b.into() })],
                        0,
                    );
                }
            }
            [cmd @ ("backspace" | "submit" | "escape")] => {
                if !engine.editing_text() {
                    return Err(error("Expected focused input"));
                }
                update(
                    engine,
                    &mut paused,
                    &[Input::Key(match *cmd {
                        "backspace" => 8,
                        "submit" => 13,
                        _ => 27,
                    })],
                    0,
                );
            }
            ["drag", x, y, u, v] => {
                let (x, y, u, v) = (number(x)?, number(y)?, number(u)?, number(v)?);
                if x >= 900 || y >= 540 || u >= 900 || v >= 540 {
                    return Err(error("drag outside the stage"));
                }
                update(
                    engine,
                    &mut paused,
                    &[
                        Input::Down(Point {
                            x: x as i32,
                            y: y as i32,
                        }),
                        Input::Drag(Point {
                            x: u as i32,
                            y: v as i32,
                        }),
                        Input::Up,
                    ],
                    0,
                );
            }
            ["click", x, y] => {
                let (x, y) = (number(x)?, number(y)?);
                if x >= 900 || y >= 540 {
                    return Err(error("click outside the stage"));
                }
                update(
                    engine,
                    &mut paused,
                    &[
                        Input::Down(Point {
                            x: x as i32,
                            y: y as i32,
                        }),
                        Input::Up,
                    ],
                    0,
                );
            }
            ["press", name] => {
                update(
                    engine,
                    &mut paused,
                    &[Input::Arrow(name.parse().map_err(error)?)],
                    0,
                );
            }
            ["space"] => {
                update(engine, &mut paused, &[Input::Key(32)], 0);
            }
            ["restart"] => {
                engine.restart();
                paused = false;
            }
            [kind @ ("counter" | "flag"), name, expected] => {
                use vetorim_engine::ScriptValue;
                let actual = match engine.script_fields().find(|(id, _)| id == name) {
                    Some((_, ScriptValue::Int(n))) if *kind == "counter" => n.to_string(),
                    Some((_, ScriptValue::Boolean(b))) if *kind == "flag" => b.to_string(),
                    _ => return Err(error(&format!("unknown {kind} {name}"))),
                };
                // Comparing canonical text rejects aliases such as 01, +1 and TRUE.
                if actual != *expected {
                    return Err(error(&format!(
                        "{kind} {name}: expected {expected}, got {actual}"
                    )));
                }
                checks += 1;
            }
            [
                kind @ ("visible" | "enabled" | "local-enabled"),
                id,
                expected,
            ] => {
                let state = engine
                    .input_state(id)
                    .ok_or_else(|| error(&format!("unknown object {id}")))?;
                let actual = match *kind {
                    "enabled" => state.blocked_by.is_none(),
                    "local-enabled" => state.local_enabled,
                    _ => state.visible,
                };
                if actual.to_string() != *expected {
                    return Err(error(&format!(
                        "{kind} {id}: expected {expected}, got {actual}"
                    )));
                }
                checks += 1;
            }
            ["position", id, x, y] => {
                let coordinate = |s: &str| {
                    s.parse::<i32>()
                        .map_err(|_| error("expected a signed 32-bit coordinate"))
                };
                let expected = Point {
                    x: coordinate(x)?,
                    y: coordinate(y)?,
                };
                let actual = engine
                    .active_position(id)
                    .ok_or_else(|| error(&format!("unknown or collected object {id}")))?;
                if expected != actual {
                    return Err(error(&format!(
                        "{id}: expected ({x}, {y}), got ({}, {})",
                        actual.x, actual.y
                    )));
                }
                checks += 1;
            }
            ["score", points, total] => {
                let expected = (number(points)? as usize, number(total)? as usize);
                if engine.score() != expected {
                    return Err(error(&format!(
                        "expected score {expected:?}, got {:?}",
                        engine.score()
                    )));
                }
                checks += 1;
            }
            ["remaining", value] => {
                let expected = number(value)?;
                if engine.remaining_ms() != Some(expected.into()) {
                    return Err(error("unexpected remaining time or untimed scene"));
                }
                checks += 1;
            }
            ["timeout", value] => {
                let expected = value
                    .parse::<bool>()
                    .map_err(|_| error("expected true or false"))?;
                if engine.timed_out() != expected {
                    return Err(error("unexpected timeout state"));
                }
                checks += 1;
            }
            ["won", value] => {
                let expected = value
                    .parse::<bool>()
                    .map_err(|_| error("expected true or false"))?;
                if engine.won() != expected {
                    return Err(error("unexpected victory state"));
                }
                checks += 1;
            }
            _ => return Err(error("unknown command or invalid argument count")),
        }
    }
    if checks == 0 {
        return Err("Replay requires at least one counter, flag, visible, enabled, local-enabled, pixel, position, score, remaining, timeout or won assertion".into());
    }
    Ok(checks)
}

#[test]
fn replay_rejects_bad_input() {
    for bad in [
        "",
        "advance 1",
        "press enter\nwon false",
        "click 900 0",
        "click 0 540",
        "click -1 0",
        "advance 4294967296",
        "pixel 900 0 123456",
        "pixel 0 540 123456",
        "pixel 0 0 0",
        "pixel 0 0 ZZZZZZ",
        "pixel 0 0 #123456",
        "won yes",
        "won true",
        "score 4 6",
        "restart extra",
        "score 0 6\ninvalid",
    ] {
        let mut e = Engine::new(
            vetorim_format::Scene::parse(include_bytes!("../../../examples/fireflies.vplay"))
                .unwrap(),
        )
        .unwrap();
        assert!(play(&mut e, bad).is_err(), "{bad}");
    }
}
#[test]
fn complete_round() {
    let mut e = Engine::new(
        vetorim_format::Scene::parse(include_bytes!("../../../examples/fireflies.vplay")).unwrap(),
    )
    .unwrap();
    play(&mut e, include_str!("../../../examples/fireflies.replay")).unwrap();
}

#[test]
fn orbit_animation() {
    let mut e = Engine::new(
        vetorim_format::Scene::parse(include_bytes!("../../../examples/orbit.vplay")).unwrap(),
    )
    .unwrap();
    play(&mut e, include_str!("../../../examples/orbit.replay")).unwrap();
}
#[test]
fn nested_animation() {
    let mut e = Engine::new(
        vetorim_format::Scene::parse(include_bytes!("../../../examples/balloon.vplay")).unwrap(),
    )
    .unwrap();
    play(&mut e, include_str!("../../../examples/balloon.replay")).unwrap();
}
#[test]
fn showing_a_collected_prize_does_not_restore_it() {
    let scene = vetorim_format::Scene::parse(br##"{
        "version":1,"background":"#ffffff","objects":[
        {"id":"a","shape":"rect","pos":{"x":0,"y":0},"size":{"x":50,"y":50},"color":"#000000","code":{"op":"collect","target":"a"}},
        {"id":"b","shape":"rect","pos":{"x":100,"y":0},"size":{"x":50,"y":50},"color":"#000000","code":{"op":"collect","target":"b"}},
        {"id":"button","shape":"rect","pos":{"x":200,"y":0},"size":{"x":50,"y":50},"color":"#000000","code":{"op":"hide","target":"a","then":[{"op":"show","target":"a"}]}}
        ]}"##).unwrap();
    let mut engine = Engine::new(scene).unwrap();
    play(&mut engine,"click 20 20\nclick 220 20\nvisible a false\nscore 1 2\nclick 20 20\nscore 1 2\nrestart\nvisible a true").unwrap();
}

#[test]
fn visibility_follows_parents() {
    let bytes = include_bytes!("../../../tests/visibility.vplay");
    let scene = vetorim_format::Scene::parse(bytes).unwrap();
    let mut e = Engine::new(scene).unwrap();
    let point = Point { x: 50, y: 50 };
    assert_eq!(e.pick(point), Some(1));
    e.click(Point { x: 450, y: 50 });
    assert_eq!(e.pick(point), Some(0));
    assert_eq!(e.pick_next(point, Some(0)), Some(0));
    assert_eq!(e.frame().len(), 3);
    e.restart();
    assert_eq!(
        execute(
            &mut e,
            include_str!("../../../tests/visibility.replay"),
            &mut Pixels::default()
        )
        .unwrap(),
        12
    );
    let invalid = std::str::from_utf8(bytes)
        .unwrap()
        .replace(r#""target": "front""#, r#""target": "missing""#);
    assert!(Engine::new(vetorim_format::Scene::parse(invalid.as_bytes()).unwrap()).is_err());
}

#[test]
fn typed_replay_state() {
    let scene = vetorim_format::Scene::parse(
        br##"{
        "version":1, "background":"#123456",
        "objects":[{"id":"button","shape":"rect","pos":{"x":0,"y":0},
        "size":{"x":80,"y":80},"color":"#ffffff",
        "code":{"op":"increment","target":"n","then":[{"op":"flip","target":"ready"}],
        "flags":[{"name":"ready","initial":false}],
        "counters":[{"name":"n","initial":2147483647}]}}]}"##,
    )
    .unwrap();
    let mut e = Engine::new(scene).unwrap();
    let mut pixels = Pixels::default();
    assert_eq!(execute(&mut e,"counter n 2147483647 # max\nflag ready false\nclick 20 20\ncounter n -2147483648\nflag ready true\nrestart\nflag ready false",&mut pixels).unwrap(),5);
    for bad in [
        "enabled button True",
        "enabled button false",
        "enabled absent true",
        "enabled button true extra",
        "local-enabled button",
        "local-enabled button 1",
        "local-enabled absent false",
        "counter n -2147483648",
        "counter n 2147483648",
        "counter n +2147483647",
        "counter n 02147483647",
        "counter N 2147483647",
        "counter n 2147483647 x",
        "flag n true",
        "counter ready 0",
        "flag ready False",
        "flag ready CHECK_PIXELS",
        "flag ready 0",
        "flag ready true",
        "flag absent false",
        "flag ready",
    ] {
        let script = format!("# heading\n\n  flag ready false # check\n{bad}");
        assert!(
            play(&mut e, &script)
                .unwrap_err()
                .starts_with("Replay line 4:"),
            "{bad}"
        );
    }
}

#[test]
fn position_errors_report_the_line() {
    let mut e = Engine::new(
        vetorim_format::Scene::parse(include_bytes!("../../../examples/fireflies.vplay")).unwrap(),
    )
    .unwrap();
    for bad in [
        "visible unknown false",
        "visible firefly0 false",
        "visible firefly0 True",
        "visible firefly0 true extra",
        "position unknown 0 0",
        "position firefly0 44 96",
        "position firefly0 2147483648 95",
        "position firefly0 44",
        "position firefly0 44 95.0",
    ] {
        assert!(
            play(&mut e, &format!("position firefly0 44 95\n{bad}"))
                .unwrap_err()
                .starts_with("Replay line 2:")
        );
    }
    assert!(
        play(&mut e, "click 67 118\nposition firefly0 44 95")
            .unwrap_err()
            .contains("collected")
    );
    play(&mut e, "restart\nposition firefly0 44 95").unwrap();
}

#[test]
fn pixel_budget_and_row_order() {
    let engine = Engine::new(
        vetorim_format::Scene::parse(include_bytes!("../../../examples/orbit.vplay")).unwrap(),
    )
    .unwrap();
    let mut pixels = Pixels {
        rendered: 64,
        ..Default::default()
    };
    assert!(pixels.sample(&engine, 0, 0).unwrap_err().contains("64"));
    let mut frame = vec![0; 900 * 540 * 4];
    frame[900 * 540 * 4 - 4..].copy_from_slice(&[0x56, 0x34, 0x12, 255]);
    pixels.frame = Some(frame);
    assert_eq!(pixels.sample(&engine, 899, 539).unwrap(), 0x123456);
    assert_eq!(pixels.current(&engine).unwrap().len(), 900 * 540 * 4);
    let mut engine = engine;
    execute(&mut engine, "score 0 0\nadvance 1", &mut pixels).unwrap();
    assert!(pixels.current(&engine).unwrap_err().contains("64"));
}
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
#[test]
#[ignore = "requires a graphics adapter"]
fn rendered_projects() {
    for (source, replay) in [
        (
            include_bytes!("../../../examples/orbit.vplay").as_slice(),
            include_str!("../../../examples/orbit-pixels.replay"),
        ),
        (
            include_bytes!("../../../examples/fireflies.vplay").as_slice(),
            include_str!("../../../examples/fireflies-pixels.replay"),
        ),
    ] {
        let mut engine = Engine::new(vetorim_format::Scene::parse(source).unwrap()).unwrap();
        play(&mut engine, replay).unwrap();
        let err = play(&mut engine, "restart\npixel 0 0 ABCDEF").unwrap_err();
        assert!(
            err.starts_with("Replay line 2: pixel (0, 0): expected ABCDEF, got "),
            "{err}"
        );
    }
}
