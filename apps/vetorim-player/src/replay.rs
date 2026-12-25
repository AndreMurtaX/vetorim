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
    #[cfg(any(windows, target_os = "linux"))]
    gpu: Option<vetorim_render::gpu::Offscreen>,
    frame: Option<Vec<u8>>,
    rendered: usize,
}
impl Pixels {
    #[cfg(any(windows, target_os = "linux"))]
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
    #[cfg(not(any(windows, target_os = "linux")))]
    fn render(&mut self, _: &Engine) -> Result<Vec<u8>, String> {
        Err("Pixel assertions require a wgpu adapter on Windows or Linux".into())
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

pub fn capture(engine: &mut Engine, path: &Path, output: &Path) -> Result<(), String> {
    if !cfg!(any(windows, target_os = "linux")) {
        return Err("Frame capture requires Windows or Linux with a wgpu adapter".into());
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
            Some(&("advance" | "click" | "space" | "restart" | "press"))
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
            ["click", x, y] => {
                let (x, y) = (number(x)?, number(y)?);
                if x >= 900 || y >= 540 {
                    return Err(error("click outside the stage"));
                }
                update(
                    engine,
                    &mut paused,
                    &[Input::Down(Point {
                        x: x as i32,
                        y: y as i32,
                    })],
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
                update(engine, &mut paused, &[Input::Key(82)], 0);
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
        return Err("Replay requires at least one pixel, position, score, remaining, timeout or won assertion".into());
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
fn position_errors_report_the_line() {
    let mut e = Engine::new(
        vetorim_format::Scene::parse(include_bytes!("../../../examples/fireflies.vplay")).unwrap(),
    )
    .unwrap();
    for bad in [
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
#[cfg(any(windows, target_os = "linux"))]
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
