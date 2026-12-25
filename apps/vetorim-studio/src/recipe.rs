//! Replay a small, closed set of Studio edits without a native window.
use super::{Easing, Input, Point, Scene, Studio};
use std::{io::Read, path::Path};

pub fn run(source: &Path, recipe: &Path, output: &Path) -> Result<(), String> {
    if output.extension().and_then(|e| e.to_str()) != Some("json") {
        return Err("Use a new .json output path".into());
    }
    let mut text = String::new();
    std::fs::File::open(recipe)
        .and_then(|file| file.take(65537).read_to_string(&mut text))
        .map_err(|e| format!("{}: {e}", recipe.display()))?;
    let studio = apply(Scene::read(source)?, &text)?;
    studio.source.save_new(output)?;
    println!("Created {}", output.display());
    Ok(())
}

fn apply(source: Scene, text: &str) -> Result<Studio, String> {
    if text.len() > 65536 {
        return Err("Recipe exceeds 64 KiB".into());
    }
    let mut studio = Studio::new(source)?;
    let mut count = 0;
    for (n, line) in text.lines().enumerate() {
        let fields: Vec<_> = line
            .split('#')
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .collect();
        if fields.is_empty() {
            continue;
        }
        count += 1;
        if count > 512 {
            return Err(format!("Recipe line {}: maximum 512 commands", n + 1));
        }
        edit(&mut studio, &fields).map_err(|e| format!("Recipe line {}: {e}", n + 1))?;
    }
    if studio.source == studio.saved {
        return Err("Recipe made no changes".into());
    }
    Ok(studio)
}

fn point(x: &str, y: &str) -> Result<Point, String> {
    let coordinate = |s: &str| {
        s.parse::<i32>()
            .map_err(|_| "expected integer coordinates".to_string())
    };
    let p = Point {
        x: coordinate(x)?,
        y: coordinate(y)?,
    };
    if !(0..900).contains(&p.x) || !(0..540).contains(&p.y) {
        return Err("point outside the stage".into());
    }
    Ok(p)
}
// A recipe must either reach the exact requested center or fail before committing.
fn motion_point(s: &Studio, i: usize, x: &str, y: &str) -> Result<Point, String> {
    let p = point(x, y)?;
    let origin = s.engine.world_pos(i).ok_or("invalid selection")?;
    let size = s.source.objects[i].size;
    if [p.x - origin.x - size.x / 2, p.y - origin.y - size.y / 2]
        .iter()
        .any(|n| !(-10000..=10000).contains(n))
    {
        return Err("destination exceeds motion offset limits".into());
    }
    Ok(p)
}
fn layer(s: &Studio, id: &str) -> Result<usize, String> {
    s.source
        .objects
        .iter()
        .position(|o| o.id == id)
        .ok_or_else(|| format!("unknown object {id}"))
}
fn action_key(op: &str, append: bool) -> Result<Input, String> {
    let key = match op {
        "toggle" => 52,
        "play" => 53,
        "pause" => 54,
        "reset" => 55,
        "reverse" => 81,
        _ => return Err("unknown action".into()),
    };
    Ok(if append {
        Input::ShiftKey(key)
    } else {
        Input::Key(key)
    })
}
fn edit(s: &mut Studio, fields: &[&str]) -> Result<(), String> {
    let send =
        |s: &mut Studio, events: &[Input]| events.iter().try_for_each(|input| s.handle(input));
    match fields {
        ["limit", "off"] => s.set_limit(None),
        ["limit", value] if value.bytes().all(|b| b.is_ascii_digit()) => s.set_limit(Some(
            value.parse().map_err(|_| "Expected whole milliseconds")?,
        )),
        ["background", rgb] => s.set_rgb(None, rgb),
        ["add", shape] => {
            let key = match *shape {
                "rect" => 49,
                "ellipse" => 50,
                "triangle" => 51,
                "diamond" => 88,
                "star" => 86,
                _ => return Err("unknown shape".into()),
            };
            s.handle(&Input::Key(key))
        }
        ["select-id", id] => s.select_layer(layer(s, id)?),
        ["parent-id", id] => s.reparent(Some(layer(s, id)?)),
        ["bind-id" | "then-id", op, id] => {
            let target = layer(s, id)?;
            s.handle(&action_key(op, fields[0] == "then-id")?)?;
            let action = s.choosing_action.take().ok_or("Select a button first")?;
            s.message.clear();
            s.assign_action(action, target)
        }
        ["select", x, y] | ["drag", x, y, _, _] => {
            let p = point(x, y)?;
            s.engine.pick(p).ok_or("no object at this point")?;
            s.handle(&Input::Down(p))?;
            if let ["drag", _, _, tx, ty] = fields {
                s.handle(&Input::Drag(point(tx, ty)?))?;
            }
            s.handle(&Input::Up)
        }
        _ => {
            let i = s.selected.ok_or("select or add an object first")?;
            let object = &s.source.objects[i];
            match fields {
                ["key", "none"] => s.bind_key(None),
                ["key", name] => s.bind_key(Some(name.parse()?)),
                ["rename", id] => s.rename_selected(id),
                ["period", value] => {
                    let ms = value
                        .parse::<u32>()
                        .ok()
                        .filter(|n| {
                            value.bytes().all(|b| b.is_ascii_digit())
                                && (100..=3_600_000).contains(n)
                        })
                        .ok_or("Expected a period from 100 through 3600000 milliseconds")?;
                    s.edit_motion(|m| m.period_ms = ms)
                }
                ["easing", "linear"] => s.edit_motion(|m| m.easing = Easing::Linear),
                ["easing", "smooth"] => s.edit_motion(|m| m.easing = Easing::Smooth),
                ["autoplay", setting @ ("on" | "off")] => {
                    s.edit_motion(|m| m.playing = *setting == "on")
                }
                ["weights", values @ ..] => s.set_weights(
                    values
                        .iter()
                        .map(|s| {
                            s.parse::<u8>()
                                .map_err(|_| "expected integer timing weights")
                        })
                        .collect::<Result<Vec<_>, _>>()?,
                ),
                ["size", w, h] => {
                    let dimension = |v: &str| {
                        v.parse::<i32>()
                            .ok()
                            .filter(|_| v.bytes().all(|b| b.is_ascii_digit()))
                            .ok_or("Expected integer dimensions")
                    };
                    s.resize(Point {
                        x: dimension(w)?,
                        y: dimension(h)?,
                    })
                }
                ["place", x, y] => s.place_selected(point(x, y)?),
                ["center"] => s.handle(&Input::Key(36)),
                ["fill", rgb] => s.set_rgb(Some(i), rgb),
                ["color"] => s.handle(&Input::Key(67)),
                ["animate"] if object.motion.is_none() => s.handle(&Input::Key(65)),
                ["collect"] if object.on_click.is_none() => s.handle(&Input::Key(71)),
                ["clear"] if object.on_click.is_some() => s.handle(&Input::Key(48)),
                ["stop", number, x, y] => {
                    let p = motion_point(s, i, x, y)?;
                    s.choose_stop(
                        number
                            .parse()
                            .map_err(|_| "expected a destination number")?,
                    )?;
                    send(s, &[Input::Target(p), Input::Up])?;
                    s.active_stop = None;
                    Ok(())
                }
                ["destination", x, y] | ["append", x, y] if object.motion.is_some() => {
                    let p = motion_point(s, i, x, y)?;
                    if fields[0] == "append" {
                        s.handle(&Input::Key(75))?;
                    }
                    send(s, &[Input::Target(p), Input::Up])
                }
                ["bind" | "then", op, x, y] => {
                    let shortcut = action_key(op, fields[0] == "then")?;
                    send(s, &[shortcut, Input::Down(point(x, y)?), Input::Up])
                }
                ["parent", x, y] => {
                    send(s, &[Input::Key(80), Input::Down(point(x, y)?), Input::Up])
                }
                _ => Err("invalid command, arguments or selection state".into()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn empty() -> Scene {
        Scene::parse(include_bytes!("../../../examples/empty.json")).unwrap()
    }
    // Independent test adapter for the two checked-in Player scenarios.
    fn preview_replay(recipe: &str, replay: &str, expected: usize) {
        let mut s = apply(empty(), recipe).unwrap();
        let original = (
            s.source.clone(),
            s.saved.clone(),
            s.selected,
            s.undo.clone(),
            s.redo.clone(),
        );
        let mut checks = 0;
        let mut frame = s.update(&[Input::Key(32)], 0);
        for line in replay.lines() {
            let fields: Vec<_> = line.split('#').next().unwrap().split_whitespace().collect();
            let event = match fields.as_slice() {
                [] => continue,
                ["advance", ms] => {
                    frame = s.update(&[], ms.parse().unwrap());
                    continue;
                }
                ["click", x, y] => Some(Input::Down(point(x, y).unwrap())),
                ["press", key] => Some(Input::Arrow(key.parse().unwrap())),
                ["space"] => Some(Input::Key(70)),
                ["restart"] => Some(Input::Key(82)),
                _ => None,
            };
            if let Some(event) = event {
                frame = s.update(&[event], 0);
                continue;
            }
            assert!(s.preview && frame.selected.is_none() && frame.path.is_none());
            match fields.as_slice() {
                ["position", id, x, y] => {
                    let position = Point {
                        x: x.parse().unwrap(),
                        y: y.parse().unwrap(),
                    };
                    assert_eq!(s.engine.active_position(id), Some(position), "{line}");
                }
                ["won", value] => {
                    assert_eq!(s.engine.won(), value.parse::<bool>().unwrap(), "{line}")
                }
                ["timeout", value] => assert_eq!(
                    s.engine.timed_out(),
                    value.parse::<bool>().unwrap(),
                    "{line}"
                ),
                ["remaining", ms] => {
                    assert_eq!(s.engine.remaining_ms(), Some(ms.parse().unwrap()), "{line}")
                }
                ["score", a, b] => assert_eq!(
                    s.engine.score(),
                    (a.parse().unwrap(), b.parse().unwrap()),
                    "{line}"
                ),
                _ => panic!("Unsupported preview check: {line}"),
            }
            assert!(frame.figures == s.engine.frame(), "{line}");
            checks += 1;
        }
        assert_eq!(checks, expected);
        let edit = s.update(&[Input::Key(32)], 0);
        assert!(!s.preview && edit.dirty && s.engine.elapsed_ms() == 0);
        assert!((s.source, s.saved, s.selected, s.undo, s.redo) == original);
    }

    #[test]
    fn rewind_preview_replay() {
        preview_replay(
            include_str!("../../../examples/rewind.recipe"),
            include_str!("../../../examples/rewind.replay"),
            10,
        );
    }
    #[test]
    fn reverse_program() {
        let mut s=apply(empty(),"add rect\nrename mover\nanimate\nplace 100 100\nadd ellipse\nrename button\nplace 500 100\nadd star\ncollect\nlimit 5000\nselect-id button").unwrap();
        for command in ["reverse missing", "reverse button"] {
            let mut invalid = s.source.clone();
            invalid.objects[1].on_click = Some(command.into());
            assert!(invalid.compile(vetorim_compiler::compile).is_err());
        }
        let target = Input::Down(Point { x: 140, y: 140 });
        s.update(&[Input::Key(81), target], 0);
        assert_eq!(
            s.source.objects[1].on_click.as_deref(),
            Some("reverse mover")
        );
        s.update(&[Input::ShiftKey(81), target], 0);
        assert_eq!(
            s.source.objects[1].on_click.as_deref(),
            Some("reverse mover; reverse mover")
        );
        s.update(&[Input::Undo, Input::Key(32)], 0);
        s.update(&[], 500);
        let at = s.engine.active_position("mover");
        s.update(&[Input::Down(Point { x: 540, y: 140 })], 0);
        assert_eq!(s.engine.active_position("mover"), at);
        s.update(&[], 500);
        assert_eq!(
            s.engine.active_position("mover"),
            Some(Point { x: 100, y: 100 })
        );
        assert_eq!(s.engine.remaining_ms(), Some(4000));
    }
    #[test]
    fn rush_preview_replay() {
        preview_replay(
            include_str!("../../../examples/rush.recipe"),
            include_str!("../../../examples/rush.replay"),
            18,
        );
    }
    #[test]
    fn pace_preview_replay() {
        preview_replay(
            include_str!("../../../examples/pace.recipe"),
            include_str!("../../../examples/pace.replay"),
            10,
        );
    }

    #[test]
    fn exact_colors() {
        let mut s = apply(
            empty(),
            "background 0a12be # sky\nadd ellipse\nfill ffa00c\nfill FFA00C",
        )
        .unwrap();
        assert_eq!(s.source.background, "#0A12BE");
        assert_eq!(s.source.objects[0].color, "#FFA00C");
        assert_eq!(s.undo.len(), 3);
        s.handle(&Input::Undo).unwrap();
        assert_eq!(s.source.objects[0].color, "#FF7966");
        s.set_rgb(None, "0A12be").unwrap();
        s.handle(&Input::Redo).unwrap();
        assert_eq!(s.source.objects[0].color, "#FFA00C");
        let frame = s.update(&[], 0);
        assert_eq!(
            (frame.background, frame.figures[0].rgb),
            (0x0A12BE, 0xFFA00C)
        );
        for invalid in [
            "fill 123456",
            "add rect\nfill #FFFFFF",
            "background 12345",
            "background +12345",
            "background 1234567",
            "add rect\nfill X12F00",
            "background 123456 extra",
        ] {
            assert!(apply(empty(), invalid).is_err(), "{invalid}");
        }
    }
    #[test]
    fn reject_unreachable_destinations() {
        let mut source = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        source.objects[0].pos.x = -10000;
        for command in ["stop 1 899 0", "destination 899 0", "append 899 0"] {
            assert!(
                apply(source.clone(), &format!("select-id ball\n{command}"))
                    .err()
                    .unwrap()
                    .contains("offset limits")
            );
        }
    }
    #[test]
    fn resize_layers() {
        use vetorim_format::Arrow::*;
        for bad in [
            "size 1 0",
            "size 10001 5",
            "size -1 2",
            "size 1.5 1",
            "size +2 3",
            "size 2147483648 1",
            "size 10",
        ] {
            assert!(apply(empty(), &format!("add rect\n{bad}")).is_err());
        }
        let mut s=apply(empty(),"add ellipse\nsize 200 40\nanimate\nadd rect\nplace 300 100\nparent-id obj1\nselect-id obj1").unwrap();
        let child = s.engine.world_pos(1);
        let source = s.source.clone();
        assert_eq!(s.engine.pick(Point { x: 600, y: 250 }), Some(0));
        assert_eq!(s.engine.pick(Point { x: 600, y: 232 }), None);
        let f = s.update(&[Input::Resize(Left), Input::Resize(Down)], 0);
        assert_eq!(f.figures[0].size, Point { x: 190, y: 50 });
        assert_eq!(s.engine.world_pos(1), child);
        let mut expected = source.clone();
        expected.objects[0].size = Point { x: 190, y: 50 };
        assert!(s.source == expected);
        s.update(&[Input::Undo, Input::Undo], 0);
        assert!(s.source == source);
        s.update(
            &[
                Input::Redo,
                Input::Redo,
                Input::Key(32),
                Input::Resize(Right),
                Input::Key(32),
            ],
            0,
        );
        assert!(s.source == expected);
        s.update(&[Input::Resize(Right), Input::Resize(Up)], 0);
        assert!(s.source == source);
        edit(&mut s, &["size", "1", "10000"]).unwrap();
        let count = s.undo.len();
        s.update(&[Input::Resize(Left), Input::Resize(Down)], 0);
        assert_eq!(s.undo.len(), count);
        assert_eq!(s.source.objects[0].size, Point { x: 1, y: 10000 });
    }
    #[test]
    fn round_limit_history() {
        assert!(apply(empty(), "limit 5000").is_err());
        for invalid in ["99", "3600001", "+200", "-100", "1.0", "4294967296", "1 2"] {
            assert!(apply(empty(), &format!("add rect\ncollect\nlimit {invalid}")).is_err());
        }
        let mut s = apply(empty(), "add rect\ncollect\nlimit 100").unwrap();
        for key in [46, 48, 71] {
            let source = s.source.clone();
            assert!(s.handle(&Input::Key(key)).is_err());
            assert!(s.source == source);
        }
        s.handle(&Input::Key(84)).unwrap();
        assert_eq!(s.source.time_limit_ms, None);
        for expected in [Some(5000), Some(10000), Some(30000), Some(60000), None] {
            s.handle(&Input::Key(84)).unwrap();
            assert_eq!(s.source.time_limit_ms, expected);
        }
        edit(&mut s, &["limit", "3600000"]).unwrap();
        edit(&mut s, &["limit", "off"]).unwrap();
        s.handle(&Input::Undo).unwrap();
        assert_eq!(s.source.time_limit_ms, Some(3600000));
        s.handle(&Input::Redo).unwrap();
        assert_eq!(s.source.time_limit_ms, None);
    }
    #[test]
    fn preview_does_not_charge_editing_time() {
        let mut s = apply(empty(), "add ellipse\ncollect").unwrap();
        let preview = Input::Key(32);
        s.update(&[Input::Key(84), preview], 6000);
        assert_eq!(s.engine.remaining_ms(), Some(5000));
        s.update(&[preview, Input::Undo], 0);
        assert_eq!(s.source.time_limit_ms, None);
        s.update(&[Input::Redo, preview], 6000);
        assert_eq!(s.engine.remaining_ms(), Some(5000));
        s.update(&[preview], 0);
        s.set_limit(None).unwrap();
        s.update(&[Input::Undo, preview], 6000);
        assert_eq!(s.engine.remaining_ms(), Some(5000));
        s.update(&[Input::Key(70)], 4999);
        assert!(s.paused && s.engine.remaining_ms() == Some(1));
        s.update(&[Input::Key(70)], 9000);
        assert_eq!(s.engine.remaining_ms(), Some(1));
        s.update(&[], 1);
        assert!(s.engine.timed_out());
    }
    #[test]
    fn timed_preview() {
        use vetorim_format::Arrow::Right;
        let mut s = apply(
            empty(),
            "add ellipse\ncollect\nkey right\nanimate\nlimit 155",
        )
        .unwrap();
        s.update(&[Input::Key(32)], 800);
        assert_eq!(s.engine.remaining_ms(), Some(155));
        s.update(&[Input::Key(70)], 0);
        s.update(&[Input::Arrow(Right)], 999);
        assert_eq!(s.engine.remaining_ms(), Some(155));
        s.update(&[Input::Key(78)], 999);
        assert_eq!(s.engine.remaining_ms(), Some(55));
        let f = s.update(&[Input::Key(78)], 999);
        assert!(s.engine.timed_out() && !s.paused && f.status.contains("Time up!"));
        assert_eq!(s.engine.elapsed_ms(), 155);
        let pos = f.figures[0].pos;
        let mut reference = super::super::load(&s.source).unwrap();
        reference.advance(155);
        assert_eq!(reference.world_pos(0), Some(pos));
        s.update(&[Input::Arrow(Right), Input::Key(70)], 999);
        assert!(s.engine.timed_out() && s.engine.score() == (0, 1));
        assert_eq!(s.engine.world_pos(0), Some(pos));
        s.update(&[Input::Key(82)], 500);
        assert_eq!(s.engine.remaining_ms(), Some(155));
        s.update(&[Input::Arrow(Right)], 155);
        assert!(s.engine.timed_out() && !s.engine.won());
        s.update(&[Input::Key(82)], 500);
        let f = s.update(&[Input::Arrow(Right)], 154);
        assert!(s.engine.won() && f.status.contains("0.001 s left"));
    }
    #[test]
    fn arrow_bindings() {
        use vetorim_format::Arrow::*;
        for invalid in [
            "key left",
            "add rect\nkey up",
            "add rect\ncollect\nkey a",
            "add rect\ncollect\nkey up\nadd ellipse\nanimate\nkey up",
        ] {
            assert!(apply(empty(), invalid).is_err());
        }
        let mut s = apply(empty(), "add ellipse\ncollect\nkey left").unwrap();
        s.update(&[Input::Key(68)], 0);
        assert_eq!(s.source.objects[1].key, None);
        let before = s.source.clone();
        assert!(s.bind_key(Some(Left)).is_err());
        assert!(s.source == before);
        s.update(&[Input::Key(87)], 0);
        assert_eq!(s.source.objects[1].key, Some(Up));
        s.update(&[Input::Key(71)], 0);
        assert_eq!(s.source.objects[1].key, None);
        s.update(&[Input::Undo], 0);
        assert_eq!(s.source.objects[1].key, Some(Up));
        s.update(&[Input::Key(48)], 0);
        assert_eq!(s.source.objects[1].key, None);
        s.update(&[Input::Undo], 0);
        edit(&mut s, &["key", "none"]).unwrap();
        assert_eq!(s.source.objects[1].key, None);
        assert!(s.source.objects[1].on_click.is_some());
    }
    #[test]
    fn arrow_preview_and_restart() {
        use vetorim_format::Arrow::*;
        let mut s = apply(
            empty(),
            "add ellipse\nanimate\nkey left\nadd rect\nplace 20 20\ncollect\nkey up\nadd rect\nplace 30 200\nbind-id reset obj1\nkey right",
        )
        .unwrap();
        let source = s.source.clone();
        let start = s.engine.world_pos(0);
        s.update(&[Input::Key(32), Input::Key(70), Input::Arrow(Up)], 400);
        assert_eq!(s.engine.score(), (0, 1));
        s.update(&[Input::Key(70), Input::Arrow(Left)], 0);
        s.update(&[], 500);
        assert_eq!(s.engine.world_pos(0), start);
        s.update(&[Input::Down(Point { x: 450, y: 270 })], 500);
        let moved = s.engine.world_pos(0);
        assert_ne!(moved, start);
        s.update(&[Input::Arrow(Up), Input::Arrow(Right)], 500);
        assert!(s.engine.won() && s.engine.world_pos(0) == moved);
        s.update(&[Input::Key(82)], 0);
        assert_eq!(s.engine.score(), (0, 1));
        s.update(&[Input::Key(32)], 0);
        assert!(s.source == source);
    }
    #[test]
    fn direct_references() {
        let mut s = apply(
            empty(),
            "add rect\nanimate\nadd ellipse\nparent-id obj1\nadd triangle",
        )
        .unwrap();
        let center = Point { x: 410, y: 230 };
        assert_eq!(s.engine.world_pos(1), Some(center));
        let original = s.source.clone();
        for command in [
            "bind-id play Obj1",
            "bind-id play obj2",
            "then-id play obj1",
            "bind-id collect obj1",
            "parent-id obj3",
            "parent-id missing",
        ] {
            assert!(edit(&mut s, &command.split_whitespace().collect::<Vec<_>>()).is_err());
            assert!(s.source == original && s.choosing_action.is_none());
        }
        edit(&mut s, &["bind-id", "reset", "obj1"]).unwrap();
        let first = s.source.clone();
        edit(&mut s, &["then-id", "play", "obj1"]).unwrap();
        assert_eq!(
            s.source.objects[2].on_click.as_deref(),
            Some("reset obj1; play obj1")
        );
        s.handle(&Input::Undo).unwrap();
        assert!(s.source == first);
        s.handle(&Input::Redo).unwrap();
        for _ in 2..16 {
            edit(&mut s, &["then-id", "pause", "obj1"]).unwrap();
        }
        assert!(edit(&mut s, &["then-id", "play", "obj1"]).is_err());
        assert!(edit(&mut s, &["bind-id", "play", "obj1"]).is_err());
        edit(&mut s, &["select-id", "obj1"]).unwrap();
        assert!(edit(&mut s, &["parent-id", "obj2"]).is_err());
        assert!(
            apply(
                empty(),
                "add ellipse\ncollect\nanimate\nadd rect\nparent-id obj1"
            )
            .is_err()
        );
        assert!(apply(empty(), "add ellipse\ncollect\nanimate\nbind-id play obj1").is_err());
        assert!(apply(empty(), "add ellipse\ncollect\nanimate\nthen-id play obj1").is_err());
    }
    #[test]
    fn offstage_target() {
        let mut scene = apply(empty(), "add ellipse\nanimate\nadd rect")
            .unwrap()
            .source;
        scene.objects[0].pos.x = -500;
        let s = apply(scene, "select-id obj2\nparent-id obj1\nbind-id toggle obj1").unwrap();
        assert_eq!(s.engine.world_pos(1), Some(Point { x: 410, y: 230 }));
        assert_eq!(s.source.objects[1].on_click.as_deref(), Some("toggle obj1"));
    }
    #[test]
    fn rename_graph() {
        assert!(apply(empty(), "rename first").is_err());
        let mut s=apply(empty(),"add rect\nplace 100 100\nanimate\nadd ellipse\nrename obj10\nparent 140 140\nadd triangle\nbind reset 140 140\nthen play 140 140\nselect-id obj1").unwrap();
        let saved = s.source.clone();
        let pos = s.engine.world_pos(1);
        let count = s.undo.len();
        for bad in [
            "",
            "obj10",
            "x-y",
            "two words",
            "nonasciié",
            &"a".repeat(65),
        ] {
            assert!(s.rename_selected(bad).is_err());
            assert!(s.source == saved && s.undo.len() == count && s.selected == Some(0));
        }
        edit(&mut s, &["rename", "ship"]).unwrap();
        assert_eq!(s.undo.len(), count + 1);
        assert_eq!(s.source.objects[0].on_click.as_deref(), Some("toggle ship"));
        assert_eq!(s.source.objects[1].id, "obj10");
        assert_eq!(s.source.objects[1].parent.as_deref(), Some("ship"));
        assert_eq!(
            s.source.objects[2].on_click.as_deref(),
            Some("reset ship; play ship")
        );
        assert_eq!(s.engine.world_pos(1), pos);
        let renamed = s.source.clone();
        s.handle(&Input::Undo).unwrap();
        assert!(s.source == saved);
        s.rename_selected("obj1").unwrap();
        s.handle(&Input::Redo).unwrap();
        assert!(s.source == renamed);
    }
    #[test]
    fn rename_collectible() {
        let mut s = apply(empty(), "add ellipse\ncollect\nrename star_1").unwrap();
        assert_eq!(
            s.source.objects[0].on_click.as_deref(),
            Some("collect star_1")
        );
        s.update(&[Input::Key(32), Input::Down(Point { x: 450, y: 270 })], 0);
        assert!(s.engine.won());
    }
    #[test]
    fn easing_edits() {
        for invalid in [
            "easing Linear",
            "easing",
            "easing step",
            "easing linear smooth",
        ] {
            assert!(apply(empty(), &format!("add rect\nanimate\n{invalid}")).is_err());
        }
        assert!(apply(empty(), "easing linear").is_err());
        assert!(apply(empty(), "add rect\neasing linear").is_err());
        let mut s = apply(empty(), "add ellipse\nanimate\neasing linear").unwrap();
        let original = s.source.clone();
        let n = s.undo.len();
        edit(&mut s, &["easing", "linear"]).unwrap();
        assert_eq!(s.undo.len(), n);
        s.handle(&Input::Key(77)).unwrap();
        assert!(
            s.source.objects[0]
                .motion
                .as_ref()
                .unwrap()
                .easing
                .is_smooth()
        );
        s.handle(&Input::Undo).unwrap();
        assert!(s.source == original);
        s.handle(&Input::Redo).unwrap();
        assert!(
            s.source.objects[0]
                .motion
                .as_ref()
                .unwrap()
                .easing
                .is_smooth()
        );
        s.handle(&Input::Key(32)).unwrap();
        let before = s.source.clone();
        s.handle(&Input::Key(77)).unwrap();
        assert!(s.source == before);
    }
    #[test]
    fn exact_period_and_autoplay() {
        for invalid in [
            "period 99",
            "period 3600001",
            "period 4294967296",
            "period 1.5",
            "period +100",
            "period -500",
            "period 0x100",
            "period 1 2",
            "autoplay true",
            "autoplay On",
            "autoplay",
        ] {
            assert!(
                apply(empty(), &format!("add ellipse\nanimate\n{invalid}")).is_err(),
                "{invalid}"
            );
        }
        for command in ["period 2157", "autoplay off"] {
            assert!(apply(empty(), command).is_err());
            assert!(apply(empty(), &format!("add ellipse\n{command}")).is_err());
        }
        let mut s = apply(
            empty(),
            "add ellipse\nanimate\nappend 600 300\nweights 1 2 3\nperiod 100\nautoplay off",
        )
        .unwrap();
        let original = s.source.clone();
        let history = s.undo.len();
        edit(&mut s, &["period", "100"]).unwrap();
        edit(&mut s, &["autoplay", "off"]).unwrap();
        assert_eq!(s.undo.len(), history);
        edit(&mut s, &["period", "3600000"]).unwrap();
        edit(&mut s, &["autoplay", "on"]).unwrap();
        let mut expected = original.clone();
        let m = expected.objects[0].motion.as_mut().unwrap();
        m.period_ms = 3600000;
        m.playing = true;
        assert!(s.source == expected);
        for _ in 0..2 {
            s.handle(&Input::Undo).unwrap();
        }
        assert!(s.source == original);
        edit(&mut s, &["period", "100"]).unwrap();
        for _ in 0..2 {
            s.handle(&Input::Redo).unwrap();
        }
        assert!(s.source == expected);
        edit(&mut s, &["period", "2157"]).unwrap();
        assert_eq!(s.source.objects[0].motion.as_ref().unwrap().period_ms, 2157);
    }
    #[test]
    fn launch_preview() {
        let mut s = apply(empty(), include_str!("../../../examples/launch.recipe")).unwrap();
        let start = Point { x: 140, y: 230 };
        let first = Point { x: 410, y: 50 };
        assert_eq!(s.update(&[Input::Key(32)], 700).figures[0].pos, start);
        assert_eq!(
            s.update(&[Input::Down(Point { x: 180, y: 270 })], 500)
                .figures[0]
                .pos,
            first
        );
        assert_eq!(s.update(&[], 1000).figures[0].pos, Point { x: 680, y: 230 });
        assert_eq!(s.update(&[Input::Key(82)], 1000).figures[0].pos, start);
        assert_eq!(s.update(&[], 500).figures[0].pos, start);
    }
    #[test]
    fn recipe_timing_bounds() {
        for invalid in [
            "weights",
            "weights 0 2",
            "weights 1",
            "weights 1 2 3",
            "weights 1 101",
            "weights 256 2",
            "weights 1 -1",
        ] {
            assert!(apply(empty(), &format!("add rect\nanimate\n{invalid}")).is_err());
        }
        let s = apply(empty(), "add rect\nanimate\nweights 1 100").unwrap();
        assert_eq!(
            s.source.objects[0].motion.as_ref().unwrap().weights,
            [1, 100]
        );
    }
    #[test]
    fn stop_number_and_nested_offsets() {
        let source = Scene::parse(include_bytes!("../../../examples/balloon.json")).unwrap();
        for arg in ["0", "2", "-1", "text", "99999999999999999999999"] {
            assert!(
                apply(
                    source.clone(),
                    &format!("select-id basket\nstop {arg} 140 240")
                )
                .is_err()
            );
        }
        let s = apply(
            source,
            "select-id basket\nappend 410 230\nstop 1 300 320\ndestination 320 310",
        )
        .unwrap();
        let i = s.selected.unwrap();
        let m = s.source.objects[i].motion.as_ref().unwrap();
        assert_eq!(m.delta, Point { x: 115, y: 7 });
        assert_eq!(m.waypoints, [Point { x: 135, y: -3 }]);
        assert_eq!(m.period_ms, 1600);
    }
    #[test]
    fn place_nested_layer() {
        let source = Scene::parse(include_bytes!("../../../examples/balloon.json")).unwrap();
        let s = apply(source.clone(), "select-id badge\nplace 310 260").unwrap();
        let i = s.selected.unwrap();
        assert_eq!(s.engine.world_pos(i), Some(Point { x: 310, y: 260 }));
        assert_eq!(s.source.objects[i].parent.as_deref(), Some("basket"));
        let mut data = Vec::new();
        s.source.write_to(&mut data).unwrap();
        let reopened = Studio::new(Scene::parse(&data).unwrap()).unwrap();
        assert_eq!(reopened.engine.world_pos(i), s.engine.world_pos(i));
        assert!(apply(source, "select-id badge\nplace 900 0").is_err());
    }
    #[test]
    fn select_hidden_by_id() {
        let source = apply(empty(), "add rect\nadd ellipse\nselect-id obj1\ncolor")
            .unwrap()
            .source;
        assert_eq!(source.objects[0].color, "#FFE39C");
        assert_eq!(source.objects[1].color, "#FF7966");
        let error = apply(source, "select-id Obj1").err().unwrap();
        assert!(error.contains("line 1") && error.contains("Obj1"));
    }
    #[test]
    fn invalid_edits() {
        for bad in [
            "",
            "select 1 1",
            "drag 450 270 80 90",
            "add circle",
            "add rect\nselect 900 1",
            "add rect\nselect -1 0",
            "add ellipse\nappend 100 100",
            "add ellipse\ncollect\ncollect",
            "add triangle\nparent 450 270",
            "add rect\nbind play 450 270",
            "add rect\nsave ignored.json",
            "add rect\ncolor extra",
            "add rect\nclear",
            "add ellipse\nanimate\nanimate",
        ] {
            assert!(apply(empty(), bad).is_err(), "{bad}");
        }
        assert!(apply(empty(), &"#".repeat(65537)).is_err());
        assert!(
            apply(
                empty(),
                &format!("add rect\n{}", "select 450 270\n".repeat(512))
            )
            .is_err()
        );
        assert!(
            apply(empty(), "# hello\nadd rect\nunknown")
                .err()
                .unwrap()
                .starts_with("Recipe line 3:")
        );
    }
    #[test]
    fn preview_game() {
        let mut s = apply(empty(), include_str!("../../../examples/catch.recipe")).unwrap();
        s.update(&[Input::Key(32)], 1000);
        for (x, y) in [(180, 110), (720, 430)] {
            s.update(&[Input::Down(Point { x, y }), Input::Up], 0);
        }
        assert_eq!(s.engine.score(), (2, 2));
        assert!(s.engine.won());
        s.update(&[Input::Key(82)], 0);
        assert_eq!(s.engine.score(), (0, 2));
    }
    #[test]
    fn preview_animation() {
        let mut s = apply(empty(), include_str!("../../../examples/signal.recipe")).unwrap();
        s.update(&[Input::Key(32)], 500);
        let paused = s.update(&[Input::Down(Point { x: 450, y: 460 }), Input::Up], 500);
        assert_eq!(paused.figures[0].pos, Point { x: 410, y: 50 });
        let resumed = s.update(&[Input::Down(Point { x: 450, y: 90 }), Input::Up], 500);
        assert_eq!(resumed.figures[0].pos, Point { x: 680, y: 230 });
    }
    #[test]
    fn parent_and_clear() {
        let s = apply(
            empty(),
            "add rect\ndrag 450 270 180 270\nanimate\nclear\nadd ellipse\nparent 180 270",
        )
        .unwrap();
        assert!(s.source.objects[0].on_click.is_none());
        assert_eq!(s.source.objects[1].parent.as_deref(), Some("obj1"));
        assert_eq!(s.engine.world_pos(1), Some(Point { x: 410, y: 230 }));
    }
}
