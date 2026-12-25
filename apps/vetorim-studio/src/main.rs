mod menus;
mod recipe;
mod recovery;
use vetorim_engine::Engine;
use vetorim_format::{Arrow, Easing, Motion, Object, Point, Scene, Shape};
use vetorim_render::{Frame, Input};

const EMPTY: &[u8] = include_bytes!("../../../examples/empty.json");
const BLANK_KEY: &str = "studio:blank";
const DEMO: &[u8] = include_bytes!("../../../examples/lake.json");
type Snapshot = (Scene, Option<usize>);
struct Studio {
    draft_dir: std::path::PathBuf,
    picker: fn(u32) -> Result<Option<u32>, String>,
    saved: Scene,
    recovered: bool,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    drag_start: Option<Snapshot>,
    source: Scene,
    engine: Engine,
    preview: bool,
    paused: bool,
    selected: Option<usize>,
    choosing_action: Option<&'static str>,
    choosing_parent: bool,
    adding_point: bool,
    active_stop: Option<usize>,
    targeting: bool,
    drag: Option<Point>,
    message: String,
}
#[cfg(windows)]
fn render_capture(engine: &Engine) -> Result<Vec<u8>, String> {
    let mut gpu = vetorim_render::gpu::Offscreen::new()?;
    #[cfg(test)]
    println!(
        "Studio adapter: {} {:?} {:?}",
        gpu.adapter.name, gpu.adapter.device_type, gpu.adapter.backend
    );
    gpu.draw(engine.background, &engine.frame())
}
#[cfg(not(windows))]
fn render_capture(_: &Engine) -> Result<Vec<u8>, String> {
    Err("Studio capture requires Windows".into())
}
fn load(source: &Scene) -> Result<Engine, String> {
    Engine::new(source.compile(vetorim_compiler::compile)?)
}
impl Studio {
    fn new(source: Scene) -> Result<Self, String> {
        Ok(Self {
            draft_dir: std::env::current_dir().map_err(|e| e.to_string())?,
            picker: vetorim_render::choose_color,
            saved: source.clone(),
            recovered: false,
            undo: vec![],
            redo: vec![],
            drag_start: None,
            engine: load(&source)?,
            source,
            preview: false,
            paused: false,
            selected: None,
            choosing_action: None,
            choosing_parent: false,
            adding_point: false,
            active_stop: None,
            targeting: false,
            drag: None,
            message: String::new(),
        })
    }
    fn save_as(
        &mut self,
        export: bool,
        choose: impl FnOnce(&str) -> Result<Option<std::path::PathBuf>, String>,
    ) -> Result<String, String> {
        let ext = if export { "vplay" } else { "json" };
        let Some(path) = Self::choose_path(ext, choose)? else {
            return Ok("Save canceled".into());
        };
        self.save_to(&path, export)
    }
    fn choose_path(
        ext: &str,
        choose: impl FnOnce(&str) -> Result<Option<std::path::PathBuf>, String>,
    ) -> Result<Option<std::path::PathBuf>, String> {
        let Some(mut path) = choose(ext)? else {
            return Ok(None);
        };
        let filename = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("Invalid output name")?;
        if filename.contains(':') || filename.ends_with(['.', ' ']) {
            return Err("Invalid output name".into());
        }
        if path.extension().is_none() {
            path.set_extension(ext);
        }
        if !path
            .extension()
            .is_some_and(|value| value.eq_ignore_ascii_case(ext))
        {
            return Err(format!("Choose a new .{ext} file"));
        }
        Ok(Some(path))
    }
    fn capture_with(
        &self,
        choose: impl FnOnce(&str) -> Result<Option<std::path::PathBuf>, String>,
        render: impl FnOnce(&Engine) -> Result<Vec<u8>, String>,
    ) -> Result<String, String> {
        if !self.preview || !(self.paused || self.engine.finished()) {
            return Err("Pause preview with F or finish the game before capture".into());
        }
        let Some(path) = Self::choose_path("bmp", choose)? else {
            return Ok("Capture canceled".into());
        };
        vetorim_render::bitmap::validate(&path)?;
        // The temporary renderer owns its GPU state and only borrows the engine.
        let pixels =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| render(&self.engine)))
                .map_err(|_| "Frame capture failed during GPU rendering".to_string())??;
        vetorim_render::bitmap::write_new(&path, &pixels)?;
        Ok(format!("Captured {}", path.display()))
    }
    fn save_to(&mut self, path: &std::path::Path, export: bool) -> Result<String, String> {
        let name = std::path::absolute(path).map_err(|e| e.to_string())?;
        let scene = if export {
            self.source.compile(vetorim_compiler::compile)?
        } else {
            self.source.clone()
        };
        scene.save_new(&name)?;
        if !export {
            self.saved = self.source.clone();
            self.recovered = false;
        }
        Ok(format!("Saved to {}", name.display()))
    }
    fn save_in(&mut self, dir: &std::path::Path, export: bool) -> Result<String, String> {
        let ext = if export { "vplay" } else { "json" };
        for i in 1..=9999 {
            let name = dir.join(format!("draft-{i}.{ext}"));
            if !name.exists() {
                return self.save_to(&name, export);
            }
        }
        Err("Draft limit reached".into())
    }
    fn remember(&mut self, before: Snapshot) {
        if before.0 == self.source {
            return;
        }
        if self.undo.len() == 50 {
            self.undo.remove(0);
        }
        self.undo.push(before);
        self.redo.clear();
    }
    fn restore(&mut self, redo: bool) -> Result<(), String> {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some((scene, _)) = from.last() {
            self.engine = load(scene)?;
            to.push((self.source.clone(), self.selected));
            (self.source, self.selected) = from.pop().unwrap();
            self.message.clear();
        }
        Ok(())
    }
    fn rename_selected(&mut self, id: &str) -> Result<(), String> {
        let index = self.selected.ok_or("Select a layer first")?;
        let old = &self.source.objects[index].id;
        if old == id {
            return Ok(());
        }
        if !vetorim_format::valid_id(id) || self.source.objects.iter().any(|o| o.id == id) {
            return Err(
                "Choose a unique ID of 1 to 64 ASCII letters, digits or underscores".into(),
            );
        }
        let mut next = self.source.clone();
        next.objects[index].id = id.into();
        for object in &mut next.objects {
            if object.parent.as_ref() == Some(old) {
                object.parent = Some(id.into());
            }
            if let Some(action) = &mut object.on_click {
                *action = vetorim_compiler::rename_target(action, old, id)?;
            }
        }
        self.engine = load(&next)?;
        let previous = std::mem::replace(&mut self.source, next);
        self.remember((previous, self.selected));
        self.message.clear();
        Ok(())
    }
    fn reparent(&mut self, parent: Option<usize>) -> Result<(), String> {
        let i = self.selected.ok_or("Select a child first")?;
        let world = self.engine.world_pos(i).ok_or("Invalid selection")?;
        let origin = parent
            .and_then(|p| self.engine.world_pos(p))
            .unwrap_or_default();
        let mut next = self.source.clone();
        next.objects[i].parent = parent.map(|p| self.source.objects[p].id.clone());
        next.objects[i].pos = Point {
            x: world.x - origin.x,
            y: world.y - origin.y,
        };
        self.engine = load(&next)?;
        let old = std::mem::replace(&mut self.source, next);
        self.remember((old, self.selected));
        self.message = if parent.is_some() {
            "Parent linked"
        } else {
            "Detached to stage"
        }
        .into();
        Ok(())
    }
    fn place_selected(&mut self, target: Point) -> Result<(), String> {
        let i = self.selected.ok_or("Select a layer first")?;
        let current = self.engine.world_pos(i).ok_or("Invalid selection")?;
        let mut next = self.source.clone();
        let local = &mut next.objects[i].pos;
        local.x += target.x - current.x;
        local.y += target.y - current.y;
        if !(-10000..=10000).contains(&local.x) || !(-10000..=10000).contains(&local.y) {
            return Err("Move exceeds the local coordinate range".into());
        }
        self.engine = load(&next)?;
        let old = std::mem::replace(&mut self.source, next);
        self.remember((old, self.selected));
        self.select_layer(i)
    }
    fn select_layer(&mut self, index: usize) -> Result<(), String> {
        let object = self.source.objects.get(index).ok_or("Unknown layer")?;
        let pos = self.engine.world_pos(index).ok_or("Unknown position")?;
        let outside = pos.x >= 900
            || pos.y >= 540
            || pos.x + object.size.x <= 0
            || pos.y + object.size.y <= 0;
        if self.selected != Some(index) {
            self.active_stop = None;
        }
        self.selected = Some(index);
        self.message = format!(
            "Layer {}/{}  |  {}({}, {})  |  {}{}",
            index + 1,
            self.source.objects.len(),
            if outside { "Offstage " } else { "" },
            pos.x,
            pos.y,
            self.active_stop
                .map_or_else(String::new, |index| format!("Stop {}  |  ", index + 1)),
            object.id
        );
        Ok(())
    }
    fn stop_count(&self) -> Result<usize, String> {
        self.selected
            .and_then(|i| self.source.objects[i].motion.as_ref())
            .map(|m| 1 + m.waypoints.len())
            .ok_or_else(|| "Select an animated object first".into())
    }
    fn choose_stop(&mut self, number: usize) -> Result<(), String> {
        let count = self.stop_count()?;
        if !(1..=count).contains(&number) {
            return Err(format!("Expected a destination from 1 to {count}"));
        }
        self.active_stop = Some(number - 1);
        self.message.clear();
        Ok(())
    }
    fn set_weights(&mut self, weights: Vec<u8>) -> Result<(), String> {
        let count = self.stop_count()? + 1;
        if weights.len() != count || weights.iter().any(|v| !(1..=100).contains(v)) {
            return Err(format!(
                "Expected {count} timing weights from 1 through 100"
            ));
        }
        self.edit_motion(|motion| {
            motion.weights = if weights.iter().all(|&w| w == 1) {
                Vec::new()
            } else {
                weights
            };
        })
    }
    fn edit_motion(&mut self, edit: impl FnOnce(&mut Motion)) -> Result<(), String> {
        let i = self.selected.ok_or("Select an animated object first")?;
        let mut next = self.source.clone();
        let motion = next.objects[i]
            .motion
            .as_mut()
            .ok_or("Selected object has no motion")?;
        edit(motion);
        if next == self.source {
            return Ok(());
        }
        self.engine = load(&next)?;
        let old = std::mem::replace(&mut self.source, next);
        self.remember((old, self.selected));
        self.message.clear();
        Ok(())
    }
    fn set_rgb(&mut self, layer: Option<usize>, rgb: &str) -> Result<(), String> {
        if rgb.len() != 6 || !rgb.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("Expected six hexadecimal digits RRGGBB".into());
        }
        let mut next = self.source.clone();
        let dest = match layer {
            Some(i) => &mut next.objects[i].color,
            None => &mut next.background,
        };
        let value = format!("#{}", rgb.to_ascii_uppercase());
        if dest.eq_ignore_ascii_case(&value) {
            return Ok(());
        }
        *dest = value;
        self.engine = load(&next)?;
        let old = std::mem::replace(&mut self.source, next);
        self.remember((old, self.selected));
        self.message.clear();
        Ok(())
    }
    fn assign_action(&mut self, action: &str, j: usize) -> Result<(), String> {
        let i = self.selected.ok_or("Select a button first")?;
        let target = &self.source.objects[j];
        if target.motion.is_none() {
            return Err(format!("{} has no motion", target.id));
        }
        // Existing programs can enter target selection only via the append shortcut.
        let instruction = format!("{action} {}", target.id);
        let script = match &self.source.objects[i].on_click {
            Some(previous) => format!("{previous}; {instruction}"),
            None => instruction.clone(),
        };
        let mut next = self.source.clone();
        next.objects[i].on_click = Some(script);
        self.engine = load(&next)?;
        let old = std::mem::replace(&mut self.source, next);
        self.remember((old, self.selected));
        self.message = format!(
            "Action {}   |   {instruction}   |   Shift+4–7 or Shift+Q  Append   |   0  Clear all",
            self.source.objects[i]
                .on_click
                .as_deref()
                .unwrap()
                .split(';')
                .count()
        );
        Ok(())
    }
    fn resize(&mut self, size: Point) -> Result<(), String> {
        let index = self.selected.ok_or("Select a layer first")?;
        if !(1..=10000).contains(&size.x) || !(1..=10000).contains(&size.y) {
            return Err("Width and height must be 1 through 10000 pixels".into());
        }
        let mut next = self.source.clone();
        next.objects[index].size = size;
        self.engine = load(&next)?;
        let old = std::mem::replace(&mut self.source, next);
        self.remember((old, self.selected));
        self.message = format!(
            "Size   {} x {} px   |   Ctrl+arrows   Resize",
            size.x, size.y
        );
        Ok(())
    }
    fn set_limit(&mut self, limit: Option<u32>) -> Result<(), String> {
        let mut next = self.source.clone();
        next.time_limit_ms = limit;
        self.engine = load(&next)?;
        let old = std::mem::replace(&mut self.source, next);
        self.remember((old, self.selected));
        self.message = limit.map_or_else(
            || "No time limit".into(),
            |ms| format!("Round limit   {ms} ms   |   T   Next limit"),
        );
        Ok(())
    }
    fn bind_key(&mut self, key: Option<Arrow>) -> Result<(), String> {
        let i = self.selected.ok_or("Select a layer first")?;
        let mut next = self.source.clone();
        next.objects[i].key = key;
        self.engine = load(&next)?;
        let old = std::mem::replace(&mut self.source, next);
        self.remember((old, self.selected));
        self.message = key.map_or_else(
            || "Arrow binding cleared".into(),
            |k| format!("{k:?} arrow assigned    |    W   Next binding"),
        );
        Ok(())
    }
    fn handle(&mut self, input: &Input) -> Result<(), String> {
        if let Input::Arrow(key) = *input {
            if self.preview {
                if !self.paused {
                    self.engine.press(key);
                }
                return Ok(());
            }
            return match key {
                Arrow::Left => self.handle(&Input::Key(37)),
                Arrow::Right => self.handle(&Input::Key(39)),
                _ => Ok(()),
            };
        }
        if *input == Input::Capture {
            self.message = self.capture_with(vetorim_render::choose_output, render_capture)?;
            return Ok(());
        }
        if let Input::Key(66) = input {
            if self.preview {
                self.engine.restart();
                self.paused = true;
                self.message.clear();
            }
            return Ok(());
        }
        if let Input::Key(70 | 78) = input {
            if self.preview && !self.engine.finished() {
                if matches!(input, Input::Key(78)) {
                    self.engine.advance(100);
                    self.paused = !self.engine.finished();
                } else {
                    self.paused = !self.paused;
                }
            }
            return Ok(());
        }
        // Modifiers and unused keys do not end a drag.
        if let Input::Key(k) = input
            && !matches!(
                k,
                8 | 9 | 27 | 32 | 33 | 34 | 36 | 37 | 39 | 46 | 48
                    ..=57 | 65 | 67 | 68 | 69 | 71..=77 | 79..=88 | 187 | 189
            )
        {
            return Ok(());
        }
        // Mouse moves can arrive after a shortcut has ended the gesture.
        if matches!(input, Input::TargetDrag(_)) && !self.targeting {
            return Ok(());
        }
        if !matches!(input, Input::Drag(_) | Input::TargetDrag(_)) {
            self.targeting = false;
            if let Some(start) = self.drag_start.take() {
                self.remember(start)
            }
            self.drag = None;
        }
        if matches!(
            input,
            Input::Down(_)
                | Input::Undo
                | Input::Redo
                | Input::Key(8 | 27 | 32 | 33 | 34 | 46 | 49..=51 | 68 | 75 | 86 | 88)
        ) {
            self.active_stop = None;
        }
        if self.adding_point && !matches!(input, Input::Target(_) | Input::Up) {
            self.adding_point = false;
            self.message.clear();
        }
        if let Some(action) = self.choosing_action {
            if matches!(input, Input::Up) {
                return Ok(());
            }
            self.choosing_action = None;
            self.message.clear();
            if let Input::Down(p) = input {
                let j = self.engine.pick(*p).ok_or("No object at this point")?;
                return self.assign_action(action, j);
            }
        }
        if self.choosing_parent {
            match input {
                Input::Down(p) => {
                    self.choosing_parent = false;
                    let target = self.engine.pick(*p).ok_or("No parent at this point")?;
                    return self.reparent(Some(target));
                }
                Input::Up => return Ok(()),
                _ => {
                    self.choosing_parent = false;
                    self.message.clear();
                }
            }
        }
        match input {
            Input::Undo | Input::Redo if !self.preview => {
                return self.restore(matches!(input, Input::Redo));
            }
            Input::Undo | Input::Redo => return Ok(()),
            _ => {}
        }

        match *input {
            Input::Key(32) => {
                self.preview = !self.preview;
                self.paused = false;
                self.engine = load(&self.source)?;
                self.drag = None;
                self.message.clear();
            }
            Input::Key(82) if self.preview => {
                self.paused = false;
                self.engine.restart();
                self.message.clear()
            }
            Input::Down(p) if self.preview && !self.paused => self.engine.click(p),
            Input::ShiftKey(k @ (83 | 69)) => {
                self.message = self.save_as(k == 69, vetorim_render::choose_output)?;
            }
            Input::Key(k @ (83 | 69)) => {
                self.message = self.save_in(&self.draft_dir.clone(), k == 69)?;
            }
            Input::Capture | Input::New | Input::Open | Input::Undo | Input::Redo => unreachable!(),
            _ if self.preview => {}
            Input::Arrow(_) => unreachable!(),
            Input::Resize(direction) => {
                let i = self.selected.ok_or("Select a layer first")?;
                let mut size = self.source.objects[i].size;
                match direction {
                    Arrow::Left => size.x = (size.x - 10).max(1),
                    Arrow::Right => size.x = (size.x + 10).min(10000),
                    Arrow::Up => size.y = (size.y - 10).max(1),
                    Arrow::Down => size.y = (size.y + 10).min(10000),
                }
                return self.resize(size);
            }
            Input::Key(84) => {
                let next = match self.source.time_limit_ms {
                    None => Some(5000),
                    Some(5000) => Some(10000),
                    Some(10000) => Some(30000),
                    Some(30000) => Some(60000),
                    _ => None,
                };
                return self.set_limit(next);
            }
            Input::Key(87) => {
                let i = self.selected.ok_or("Select a layer first")?;
                let current = self.source.objects[i].key;
                let choices = [Arrow::Left, Arrow::Up, Arrow::Right, Arrow::Down];
                let start = current
                    .and_then(|k| choices.iter().position(|&v| v == k))
                    .map_or(0, |i| i + 1);
                let next = choices[start..]
                    .iter()
                    .copied()
                    .find(|key| !self.source.objects.iter().any(|o| o.key == Some(*key)));
                if current.is_none() && next.is_none() {
                    return Err("All arrow keys are assigned".into());
                }
                return self.bind_key(next);
            }
            Input::Key(key @ (73 | 79)) => {
                let (layer, current) = if key == 73 {
                    let i = self.selected.ok_or("Select a layer first")?;
                    (Some(i), &self.source.objects[i].color)
                } else {
                    (None, &self.source.background)
                };
                let initial =
                    u32::from_str_radix(&current[1..], 16).map_err(|_| "Invalid RGB color")?;
                if let Some(rgb) = (self.picker)(initial)? {
                    self.set_rgb(layer, &format!("{rgb:06X}"))?;
                    self.message = format!(
                        "{}   #{rgb:06X}",
                        if layer.is_some() {
                            "Fill"
                        } else {
                            "Background"
                        }
                    );
                }
            }
            Input::Key(72) => {
                const SKY: [&str; 6] = ["10192F", "324A66", "A4DFFF", "FFFCF0", "502949", "182439"];
                let index = SKY
                    .iter()
                    .position(|rgb| self.source.background[1..].eq_ignore_ascii_case(rgb))
                    .map_or(0, |n| (n + 1) % SKY.len());
                self.set_rgb(None, SKY[index])?;
                self.message = format!(
                    "Background {}    |    H   Next color",
                    self.source.background
                );
            }
            Input::Key(36) => {
                let i = self.selected.ok_or("Select a layer first")?;
                let size = self.source.objects[i].size;
                return self.place_selected(Point {
                    x: 450 - size.x / 2,
                    y: 270 - size.y / 2,
                });
            }
            Input::ShiftKey(k @ 37..=40) => {
                let i = self.selected.ok_or("Select a layer first")?;
                let mut pos = self.engine.world_pos(i).ok_or("Invalid selection")?;
                match k {
                    37 => pos.x -= 1,
                    38 => pos.y -= 1,
                    39 => pos.x += 1,
                    _ => pos.y += 1,
                }
                return self.place_selected(pos);
            }
            Input::Key(9) | Input::ShiftKey(9) => {
                let n = self.source.objects.len();
                if n == 0 {
                    self.message = "No layers to select".into();
                    return Ok(());
                }
                // Tab starts at the front. Shift+Tab starts at the back.
                let index = if matches!(input, Input::Key(9)) {
                    self.selected.map_or(n - 1, |i| (i + n - 1) % n)
                } else {
                    self.selected.map_or(0, |i| (i + 1) % n)
                };
                return self.select_layer(index);
            }
            Input::Key(k @ (52..=55 | 81)) | Input::ShiftKey(k @ (52..=55 | 81)) => {
                let i = self.selected.ok_or("Select a button first")?;
                let append = matches!(input, Input::ShiftKey(_));
                let number = match (&self.source.objects[i].on_click, append) {
                    (None, true) => {
                        return Err("Assign the first action with 4–7 or Q before appending".into());
                    }
                    (None, false) => 1,
                    (Some(existing), _) => {
                        let program = vetorim_compiler::compile(existing)?;
                        if program.is_collect() {
                            return Err("Collection must stand alone. Press 0 to clear it.".into());
                        }
                        let n = program.instructions().count();
                        if !append {
                            return Err(format!(
                                "{n} assigned   |   Shift+4–7 or Shift+Q  Append   |   0  Clear all"
                            ));
                        }
                        if n >= vetorim_compiler::MAX_ACTIONS {
                            return Err("Maximum 16 actions per click".into());
                        }
                        n + 1
                    }
                };
                let action = match k {
                    52 => "toggle",
                    53 => "play",
                    54 => "pause",
                    55 => "reset",
                    81 => "reverse",
                    _ => unreachable!(),
                };
                self.choosing_action = Some(action);
                self.message = format!(
                    "Action {number}   |   Click an animated object to {action}   |   Esc to cancel"
                );
            }
            Input::Key(k @ (56 | 57)) | Input::ShiftKey(k @ (56 | 57)) => {
                let count = self.stop_count()?;
                let m = self.source.objects[self.selected.unwrap()]
                    .motion
                    .as_ref()
                    .unwrap();
                let mut weights = (0..=count).map(|i| m.leg_weight(i)).collect::<Vec<_>>();
                let index = if matches!(input, Input::ShiftKey(_)) {
                    count
                } else {
                    self.active_stop.unwrap_or(count - 1)
                };
                weights[index] = if k == 56 {
                    weights[index] - 1
                } else {
                    weights[index] + 1
                };
                return self.set_weights(weights);
            }
            Input::ShiftKey(_) => return Ok(()),
            Input::Key(key @ (74 | 76)) => {
                let n = self.stop_count()?;
                let from = self.active_stop.unwrap_or(n - 1);
                let to = if key == 74 {
                    (from + n - 1) % n
                } else {
                    (from + 1) % n
                };
                return self.choose_stop(to + 1);
            }
            Input::Key(75) => {
                let m = self
                    .selected
                    .and_then(|i| self.source.objects[i].motion.as_ref())
                    .ok_or("Select an animated object first")?;
                if m.waypoints.len() >= Motion::MAX_WAYPOINTS {
                    return Err("Motion limit reached (16 destinations)".into());
                }
                self.adding_point = true;
                self.message = "Right-drag to add a destination   |   Esc to cancel".into();
            }
            Input::Key(80) if self.selected.is_some() => {
                self.choosing_parent = true;
                self.message = "Click a parent object   |   Esc to cancel".into();
            }
            Input::Key(85) if self.selected.is_some() => return self.reparent(None),
            Input::Down(p) => {
                self.message.clear();
                self.selected = self.engine.pick(p);
                self.drag = self.selected.map(|i| {
                    let q = self.source.objects[i].pos;
                    Point {
                        x: q.x - p.x,
                        y: q.y - p.y,
                    }
                });
            }
            Input::Up => self.drag = None,
            Input::Target(p) | Input::TargetDrag(p) => {
                if let Some(i) = self.selected
                    && self.source.objects[i].motion.is_some()
                {
                    self.targeting = true;
                    if self.drag_start.is_none() {
                        self.drag_start = Some((self.source.clone(), self.selected));
                    }
                    let origin = self.engine.world_pos(i).ok_or("Invalid selection")?;
                    let o = &mut self.source.objects[i];
                    if let Some(m) = &mut o.motion {
                        let target = Point {
                            x: (p.x - origin.x - o.size.x / 2).clamp(-10000, 10000),
                            y: (p.y - origin.y - o.size.y / 2).clamp(-10000, 10000),
                        };
                        if self.adding_point {
                            if !m.weights.is_empty() {
                                m.weights.insert(m.weights.len() - 1, 1);
                            }
                            m.waypoints.push(target);
                            self.adding_point = false;
                        } else {
                            let index = self.active_stop.unwrap_or(m.waypoints.len());
                            if index == 0 {
                                m.delta = target;
                            } else {
                                m.waypoints[index - 1] = target;
                            }
                        }
                    }
                    self.engine = load(&self.source)?;
                    self.message.clear();
                }
            }
            Input::Drag(p) => {
                if let (Some(i), Some(d)) = (self.selected, self.drag) {
                    if self.drag_start.is_none() {
                        self.drag_start = Some((self.source.clone(), self.selected));
                    }
                    let q = p.offset(d);
                    self.source.objects[i].pos = Point {
                        x: q.x.clamp(-10000, 10000),
                        y: q.y.clamp(-10000, 10000),
                    };
                    self.engine = load(&self.source)?;
                }
            }
            Input::Key(k) => {
                self.message.clear();
                self.drag = None;
                let mut next = self.source.clone();
                let mut selected = self.selected;
                if k == 77 {
                    return self.edit_motion(|m| {
                        m.easing = match m.easing {
                            Easing::Smooth => Easing::Linear,
                            Easing::Linear => Easing::Smooth,
                        }
                    });
                }
                if matches!(k, 49..=51 | 86 | 88) || (k == 68 && selected.is_some()) {
                    let id = (1..)
                        .map(|n| format!("obj{n}"))
                        .find(|id| !next.objects.iter().any(|o| &o.id == id))
                        .unwrap();
                    if k == 68 {
                        let i = selected.unwrap();
                        let mut copy = next.objects[i].clone();
                        if let Some(action) = &copy.on_click {
                            copy.on_click =
                                Some(vetorim_compiler::duplicate(action, &copy.id, &id)?);
                        }
                        copy.id = id;
                        copy.key = None;
                        // Pick an offset in stage space, then apply it in parent space.
                        let world = self.engine.world_pos(i).ok_or("Invalid selection")?;
                        let shift = |local: i32, origin: i32, size: i32, limit: i32| {
                            if origin >= limit || origin + size <= 0 {
                                return (local + if origin >= limit { -16 } else { 16 })
                                    .clamp(-10000, 10000);
                            }
                            let low = (-10000 - local).max(-origin);
                            let high = (10000 - local).min(limit - size - origin);
                            if low <= high {
                                let preferred = if high >= 16 {
                                    16
                                } else if low <= -16 {
                                    -16
                                } else if high > 0 {
                                    high
                                } else {
                                    low
                                };
                                local + preferred.clamp(low, high)
                            } else {
                                // Oversized shapes or an extreme parent offset may leave no
                                // fully visible placement. Keep at least the original overlap.
                                let preferred = if origin + 16 >= limit { -16 } else { 16 };
                                let moved = (local + preferred).clamp(-10000, 10000);
                                let start = origin + moved - local;
                                if start < limit && start + size > 0 {
                                    moved
                                } else {
                                    local
                                }
                            }
                        };
                        copy.pos.x = shift(copy.pos.x, world.x, copy.size.x, 900);
                        copy.pos.y = shift(copy.pos.y, world.y, copy.size.y, 540);
                        next.objects.insert(i + 1, copy);
                        selected = Some(i + 1);
                    } else {
                        selected = Some(next.objects.len());
                        next.objects.push(Object {
                            id,
                            parent: None,
                            shape: match k {
                                49 => Shape::Rect,
                                50 => Shape::Ellipse,
                                51 => Shape::Triangle,
                                86 => Shape::Star,
                                88 => Shape::Diamond,
                                _ => unreachable!(),
                            },
                            pos: Point { x: 410, y: 230 },
                            size: Point { x: 80, y: 80 },
                            color: "#FF7966".into(),
                            motion: None,
                            on_click: None,
                            key: None,
                            code: None,
                        });
                    }
                } else if let Some(i) = selected {
                    let o = &mut next.objects[i];
                    match k {
                        48 => {
                            if o.on_click.take().is_some() {
                                o.key = None;
                                self.message = "Click action cleared".into();
                            }
                        }
                        8 => {
                            if let Some(m) = &mut o.motion
                                && m.waypoints.pop().is_some()
                                && !m.weights.is_empty()
                            {
                                m.weights.remove(m.weights.len() - 2);
                            }
                        }
                        37 | 39 => {
                            if let Some(m) = &mut o.motion {
                                m.period_ms = (if k == 37 {
                                    m.period_ms - 100
                                } else {
                                    m.period_ms + 100
                                })
                                .clamp(100, 3600000);
                            }
                        }
                        33 | 34 => {
                            let j = if k == 33 {
                                (i + 1).min(next.objects.len() - 1)
                            } else {
                                i.saturating_sub(1)
                            };
                            next.objects.swap(i, j);
                            selected = Some(j);
                        }
                        46 => {
                            next.objects.remove(i);
                            selected = None;
                        }
                        71 => {
                            let action = format!("collect {}", o.id);
                            if o.on_click
                                .as_ref()
                                .is_some_and(|s| s.split_whitespace().next() == Some("collect"))
                            {
                                o.on_click = None;
                                o.key = None;
                                self.message = "Collect action removed".into();
                            } else if o.on_click.is_none() {
                                o.on_click = Some(action);
                                self.message = "Collectible • Press A to add motion".into();
                            } else {
                                return Err(
                                    "This object already has an action. For a new target, press G before A."
                                        .into(),
                                );
                            }
                        }
                        67 => {
                            let colors = [
                                "#FF7966", "#FFE39C", "#39DCC6", "#7896FF", "#FFFCF0", "#16304F",
                            ];
                            let n = colors
                                .iter()
                                .position(|s| *s == o.color)
                                .map_or(0, |n| (n + 1) % colors.len());
                            o.color = colors[n].into();
                        }
                        65 => {
                            if let Some(m) = &mut o.motion {
                                m.playing = !m.playing;
                            } else {
                                o.motion = Some(Motion {
                                    delta: Point { x: 0, y: -80 },
                                    period_ms: 2000,
                                    easing: Easing::Smooth,
                                    weights: Vec::new(),
                                    waypoints: Vec::new(),
                                    playing: true,
                                });
                                if o.on_click.is_none() {
                                    o.on_click = Some(format!("toggle {}", o.id))
                                }
                            }
                        }
                        187 | 189 => {
                            let d = if k == 187 { 10 } else { -10 };
                            o.size.x = (o.size.x + d).clamp(1, 10000);
                            o.size.y = (o.size.y + d).clamp(1, 10000);
                        }
                        _ => return Ok(()),
                    }
                }
                self.engine = load(&next)?;
                let old = std::mem::replace(&mut self.source, next);
                self.remember((old, self.selected));
                self.selected = selected;
            }
        }
        Ok(())
    }
    fn recovery_warning(&self, error: &str) -> String {
        if !self.preview {
            return format!("Recovery failed. Press S to save. {error}");
        }
        let clock = self
            .engine
            .game_status()
            .unwrap_or_else(|| format!("{} ms", self.engine.elapsed_ms()));
        let state = if self.paused { "PAUSED " } else { "" };
        format!("{state}{clock}    •    Recovery failed. Press S to save.")
    }
    fn switch_document(
        &mut self,
        command: Input,
        backup: &mut recovery::Backup,
        choose: impl FnOnce() -> Result<Option<std::path::PathBuf>, String>,
    ) -> Result<bool, String> {
        if self.preview {
            return Ok(false);
        }
        if self.recovered || self.saved != self.source {
            return Err("Save your changes with S before opening another project".into());
        }
        let (mut next, key) = if command == Input::New {
            let mut blank = Self::new(Scene::parse(EMPTY)?)?;
            blank.message = "New project • Press 1, 2, 3, X or V to add a shape".into();
            (blank, BLANK_KEY.to_owned())
        } else {
            let Some(path) = choose()? else {
                return Ok(false);
            };
            if !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
                || !path.is_file()
            {
                return Err("Choose an existing .json source file".into());
            }
            let key = project_key(&path)?;
            let mut next = Self::new(Scene::read(&path)?)?;
            next.message = format!("Opened {}", path.display());
            (next, key)
        };
        next.draft_dir.clone_from(&self.draft_dir);
        backup.switch(key)?;
        *self = next;
        Ok(true)
    }
    #[cfg(test)]
    fn update(&mut self, inputs: &[Input], ms: u64) -> Frame {
        self.update_with(inputs, ms, |_, _| panic!("Unexpected document command"))
    }
    fn update_with(
        &mut self,
        inputs: &[Input],
        ms: u64,
        mut switch: impl FnMut(&mut Self, Input) -> Result<bool, String>,
    ) -> Frame {
        let timed = self.source.time_limit_ms.is_some();
        if timed
            && self.preview
            && !self.paused
            && !matches!(inputs.first(), Some(Input::Key(66 | 78 | 82)))
        {
            self.engine.advance(ms);
        }
        let mut tick = true;
        for input in inputs {
            if matches!(input, Input::New | Input::Open) {
                match switch(self, *input) {
                    // Do not replay queued edits against the replacement document.
                    Ok(true) => break,
                    Ok(false) => {}
                    Err(error) => self.message = error,
                }
                continue;
            }
            // Untimed previews discard this interval on transport commands.
            if self.preview && matches!(input, Input::Key(66 | 70 | 78 | 82)) {
                tick = false;
            }
            if let Err(e) = self.handle(input) {
                self.message = e
            }
        }
        // Editing, undo or redo can change the timing mode in this input batch.
        if self.preview && !self.paused && tick && self.source.time_limit_ms.is_none() {
            self.engine.advance(ms)
        }
        let track = self.selected.filter(|_| !self.preview).and_then(|i| {
            let o = &self.source.objects[i];
            let m = o.motion.as_ref()?;
            let world = self.engine.world_pos(i)?;
            let a = Point {
                x: world.x + o.size.x / 2,
                y: world.y + o.size.y / 2,
            };
            Some((a, m))
        });
        let status = if self.preview {
            let clock = self.engine.game_status().unwrap_or_else(|| {
                format!(
                    "Preview    {} ms    •    R   Restart",
                    self.engine.elapsed_ms()
                )
            });
            let controls = if self.engine.finished() {
                ""
            } else if self.paused {
                "PAUSED   F Resume   N +100 ms    •    "
            } else {
                "F Pause   N +100 ms    •    "
            };
            let hint = if self.message.is_empty() {
                "Space Edit"
            } else {
                &self.message
            };
            format!("{clock}    •    {controls}{hint}")
        } else if !self.message.is_empty() {
            self.message.clone()
        } else if let Some((_, m)) = track {
            format!(
                "Stop {}/{} J L | Weight {} 8 9 | Return {} Shift+8/9 | ← → {} ms | M {:?} | A {}",
                self.active_stop.unwrap_or(m.waypoints.len()) + 1,
                1 + m.waypoints.len(),
                m.leg_weight(self.active_stop.unwrap_or(m.waypoints.len())),
                m.leg_weight(m.waypoints.len() + 1),
                m.period_ms,
                m.easing,
                if m.playing {
                    "Autoplay on"
                } else {
                    "Autoplay off"
                }
            )
        } else {
            let id = self
                .selected
                .map_or("STUDIO", |i| self.source.objects[i].id.as_str());
            format!(
                "{id}    |    1 2 3   Shape      C   Color      +/−   Size      G   Target    A   Animate    4–7 Q   Action    Space   Preview"
            )
        };
        let dirty = self.recovered || self.saved != self.source;
        let status = if dirty { format!("* {status}") } else { status };
        Frame {
            dirty,
            active_point: track.and_then(|(origin, m)| {
                if self.adding_point {
                    return None;
                }
                let index = self.active_stop.unwrap_or(m.waypoints.len());
                let offset = if index == 0 {
                    m.delta
                } else {
                    m.waypoints[index - 1]
                };
                Some(origin.offset(offset))
            }),
            path: track.map(|(a, m)| {
                let mut path = vec![a, a.offset(m.delta)];
                path.extend(m.waypoints.iter().map(|p| a.offset(*p)));
                if !m.waypoints.is_empty() {
                    path.push(a);
                }
                path
            }),
            background: self.engine.background,
            figures: self.engine.frame(),
            selected: if self.preview { None } else { self.selected },
            status,
        }
    }
}
fn project_key(path: &std::path::Path) -> Result<String, String> {
    std::path::absolute(path)
        .map_err(|e| e.to_string())?
        .into_os_string()
        .into_string()
        .map_err(|_| "Invalid project path".into())
}
fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1).peekable();
    if args.peek().is_some_and(|p| p == "--edit") {
        args.next();
        let usage = "Usage: vetorim-studio --edit source.json edits.recipe new.json";
        let source = args.next().ok_or(usage)?;
        let edits = args.next().ok_or(usage)?;
        let output = args.next().ok_or(usage)?;
        if args.next().is_some() {
            return Err(usage.into());
        }
        return recipe::run(source.as_ref(), edits.as_ref(), output.as_ref());
    }
    let recover = args.peek().is_some_and(|p| p == "--recover");
    if recover {
        args.next();
    }
    let path = args.next();
    if args.next().is_some() {
        return Err("Usage: vetorim-studio [--recover] [--new | scene.json]".into());
    }
    let key = match &path {
        Some(p) if p == "--new" => BLANK_KEY.to_owned(),
        Some(p) => project_key(p.as_ref())?,
        // Stable key for snapshots created before the example was renamed.
        None => "demo:lago".into(),
    };
    let mut backup = recovery::Backup::new(
        std::path::absolute(".vetorim-recovery").map_err(|e| e.to_string())?,
        key,
    );
    let mut studio = if recover {
        let mut s = Studio::new(backup.recover()?)?;
        s.recovered = true;
        s.message = "Recovered a snapshot. Press S to save a new JSON file.".into();
        s
    } else {
        Studio::new(match path {
            Some(p) if p == "--new" => Scene::parse(EMPTY)?,
            Some(p) => Scene::read(p)?,
            None => Scene::parse(DEMO)?,
        })?
    };
    let mut warning = None;
    vetorim_render::run_with_menus("Vetorim Studio", menus::STUDIO, |inputs, ms| {
        let mut frame = studio.update_with(inputs, ms, |s, cmd| {
            s.switch_document(cmd, &mut backup, vetorim_render::choose_source)
        });
        match backup.tick(&studio.source, frame.dirty, ms) {
            Err(e) => warning = Some(e),
            Ok(()) if !frame.dirty || backup.current(&studio.source) => warning = None,
            _ => {}
        }
        if let Some(e) = &warning {
            frame.status = studio.recovery_warning(e);
        }
        frame
    })?;
    backup.finish()
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn capture_dir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vetorim-capture-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        dir
    }
    #[test]
    fn capture_preserves_preview() {
        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        let no_dialog = |_: &str| panic!("Unexpected dialog");
        let no_render = |_: &Engine| panic!("Unexpected render");
        assert!(s.capture_with(no_dialog, no_render).is_err());
        s.update(&[Input::Key(50), Input::Key(71), Input::Key(32)], 230);
        assert!(s.capture_with(no_dialog, no_render).is_err());
        s.update(&[Input::Key(70)], 0);
        s.recovered = true;
        let state = |s: &Studio| {
            (
                s.source.clone(),
                s.saved.clone(),
                s.selected,
                s.undo.clone(),
                s.redo.clone(),
                s.recovered,
                s.preview,
                s.paused,
                s.engine.elapsed_ms(),
                s.engine.score(),
            )
        };
        let before = state(&s);
        let dir = capture_dir();
        let output = dir.join("Moon 🌙.bmp");
        let choose = |ext: &str| {
            assert_eq!(ext, "bmp");
            Ok(Some(output.with_extension("")))
        };
        assert!(
            s.capture_with(|_| Ok(None), no_render)
                .unwrap()
                .contains("canceled")
        );
        assert!(s.capture_with(|_| Err("dialog".into()), no_render).is_err());
        assert!(
            s.capture_with(|_| Ok(Some(dir.join("test.png"))), no_render)
                .is_err()
        );
        assert!(
            s.capture_with(choose, |_| Err("no adapter".into()))
                .is_err()
        );
        assert!(!output.exists());
        assert!(state(&s) == before);
        let error = s
            .capture_with(choose, |_| panic!("injected GPU panic"))
            .unwrap_err();
        assert!(error.contains("GPU rendering"));
        assert!(state(&s) == before && !output.exists());
        s.capture_with(choose, |engine| {
            assert_eq!(engine.elapsed_ms(), 230);
            assert_eq!(engine.score(), (0, 1));
            Ok(vec![0; 900 * 540 * 4])
        })
        .unwrap();
        assert!(s.capture_with(choose, no_render).is_err());
        assert!(state(&s) == before);
        assert_eq!(std::fs::metadata(&output).unwrap().len(), 1458054);
        s.update(&[Input::Key(70), Input::Down(Point { x: 450, y: 270 })], 0);
        assert!(!s.paused && s.engine.won());
        let won = state(&s);
        s.capture_with(
            |_| Ok(Some(dir.join("win.BMP"))),
            |e| {
                assert!(e.frame().is_empty());
                Ok(vec![255; 900 * 540 * 4])
            },
        )
        .unwrap();
        assert!(state(&s) == won);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[cfg(windows)]
    #[test]
    #[ignore = "requires a graphics adapter"]
    fn capture_stage() {
        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        s.update(
            &[
                Input::Key(49),
                Input::Key(65),
                Input::Key(32),
                Input::Key(66),
            ],
            0,
        );
        for _ in 0..10 {
            s.update(&[Input::Key(78)], 0);
        }
        let dir = capture_dir();
        let output = dir.join("frame.bmp");
        s.capture_with(|_| Ok(Some(output.clone())), render_capture)
            .unwrap();
        assert!(s.paused && s.engine.elapsed_ms() == 1000);
        let data = std::fs::read(output).unwrap();
        let pixel = |x: usize, y: usize| {
            let i = 54 + ((539 - y) * 900 + x) * 3;
            &data[i..i + 3]
        };
        assert_eq!(pixel(450, 190), [0x66, 0x79, 0xff]);
        assert_eq!(pixel(450, 270), [0x39, 0x24, 0x18]);
        assert_eq!(pixel(450, 350), [0x39, 0x24, 0x18]);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn named_outputs() {
        let dir = std::env::temp_dir().join(format!(
            "vetorim-save-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let mut s = demo();
        s.update(&[Input::Key(50), Input::Key(65)], 0);
        let source = s.source.clone();
        s.recovered = true;
        s.save_as(false, |_| Ok(None)).unwrap();
        assert!(s.save_as(false, |_| Err("dialog".into())).is_err());
        for invalid in [
            "art.vplay",
            "draft:stream.json",
            "missing/scene.json",
            "art.",
            "art.json ",
        ] {
            assert!(s.save_as(false, |_| Ok(Some(dir.join(invalid)))).is_err());
        }
        let json = dir.join("Luna 🌙.json");
        let binary = dir.join("Moon.VPLAY");
        s.save_as(true, |ext| {
            assert_eq!(ext, "vplay");
            Ok(Some(binary.clone()))
        })
        .unwrap();
        let compiled = Scene::read(&binary).unwrap();
        assert!(compiled == source.compile(vetorim_compiler::compile).unwrap());
        Engine::new(compiled).unwrap();
        assert!(s.update(&[], 0).dirty && s.recovered);
        s.save_as(false, |ext| {
            assert_eq!(ext, "json");
            Ok(Some(dir.join("Luna 🌙")))
        })
        .unwrap();
        assert!(!s.update(&[], 0).dirty && !s.recovered);
        s.update(&[Input::Key(67)], 0);
        for (export, path) in [(true, &binary), (false, &json)] {
            let original = std::fs::read(path).unwrap();
            assert!(s.save_as(export, |_| Ok(Some(path.clone()))).is_err());
            assert_eq!(original, std::fs::read(path).unwrap());
            assert!(s.update(&[], 0).dirty);
        }
        assert!(Scene::read(&json).unwrap() == source);
        std::fs::remove_file(json).unwrap();
        std::fs::remove_file(binary).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn center_and_nudge_offstage() {
        let mut source = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        source.objects[0].pos.x = -400;
        source.objects[1].parent = Some("ball".into());
        let mut s = Studio::new(source).unwrap();
        let f = s.update(&[Input::ShiftKey(9), Input::Key(36)], 0);
        assert_eq!(f.figures[0].pos, Point { x: 400, y: 220 });
        assert_eq!(f.figures[1].pos, Point { x: 800, y: 630 });
        let motion = s.saved.objects[0].motion.clone();
        s.update(&[Input::ShiftKey(37), Input::ShiftKey(38)], 0);
        assert_eq!(s.engine.world_pos(0), Some(Point { x: 399, y: 219 }));
        s.update(&[Input::ShiftKey(39), Input::ShiftKey(40)], 0);
        assert_eq!(s.engine.world_pos(0), Some(Point { x: 400, y: 220 }));
        assert!(s.source.objects[0].motion == motion);
        s.update(&[Input::Key(39)], 0);
        assert_eq!(s.source.objects[0].motion.as_ref().unwrap().period_ms, 2500);
        s.update(&[Input::Key(9), Input::Key(36)], 0);
        assert_eq!(s.engine.world_pos(1), Some(Point { x: 400, y: 250 }));
        assert_eq!(s.source.objects[1].pos, Point { x: 0, y: 30 });
        let edited = s.source.clone();
        s.update(
            &[
                Input::Key(32),
                Input::ShiftKey(38),
                Input::Key(36),
                Input::Key(32),
            ],
            0,
        );
        assert!(edited == s.source);
    }
    #[test]
    fn move_limits_preserve_redo() {
        let mut source = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        source.objects[0].pos.x = 10000;
        let mut s = Studio::new(source).unwrap();
        s.update(&[Input::ShiftKey(9), Input::Key(68), Input::Undo], 0);
        assert!(s.handle(&Input::ShiftKey(39)).is_err());
        assert!(s.source == s.saved);
        s.update(&[Input::Redo, Input::Key(36)], 0);
        assert_eq!(s.source.objects.len(), 3);
        assert_eq!(s.engine.world_pos(1), Some(Point { x: 400, y: 220 }));
        assert_eq!(s.engine.world_pos(0).unwrap().x, 10000);
    }
    #[test]
    fn cycle_hidden_layers_without_reordering() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/empty.json")).unwrap())
                .unwrap();
        let tab = Input::Key(9);
        let back = Input::ShiftKey(9);
        assert!(!s.update(&[tab, back], 0).dirty);
        assert_eq!(s.selected, None);
        s.update(
            &[
                Input::Key(49),
                Input::Key(50),
                Input::Down(Point { x: 0, y: 0 }),
                Input::Up,
            ],
            0,
        );
        let original = s.source.clone();
        for (input, index) in [(tab, 1), (tab, 0), (tab, 1), (back, 0), (back, 1), (tab, 0)] {
            let frame = s.update(&[input], 0);
            assert_eq!(frame.selected, Some(index));
            assert!(frame.status.contains(&original.objects[index].id));
        }
        assert!(s.source == original && s.undo.len() == 2);
        s.update(&[Input::Key(67), Input::Undo, back, Input::Redo], 0);
        assert_eq!(s.source.objects[0].color, "#FFE39C");
        assert_eq!(s.source.objects[1].color, "#FF7966");
        let before = s.selected;
        let preview = s.update(&[Input::Key(32), tab], 0);
        assert!(preview.selected.is_none() && s.selected == before);
    }
    #[test]
    fn cycle_offstage_and_nested() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        scene.objects[0].pos.x = -500;
        scene.objects[1].parent = Some("ball".into());
        let mut s = Studio::new(scene).unwrap();
        let frame = s.update(&[Input::ShiftKey(9)], 0);
        assert_eq!(frame.selected, Some(0));
        assert!(frame.status.contains("Offstage (-500, 220)") && frame.path.is_some());
        let child = s.update(&[Input::ShiftKey(9)], 0);
        assert!(child.status.contains("Offstage (-100, 630)"));
        assert!(!child.dirty && s.undo.is_empty());
    }
    #[test]
    fn drag_and_history() {
        let mut a = demo();
        let start = a.source.clone();
        a.update(
            &[
                Input::Down(Point { x: 450, y: 100 }),
                Input::Drag(Point { x: 454, y: 105 }),
                Input::Drag(Point { x: 480, y: 125 }),
                Input::Up,
            ],
            0,
        );
        assert_eq!(a.undo.len(), 1);
        let moved = a.source.clone();
        assert!(moved != start);
        assert!(!a.update(&[Input::Undo], 0).dirty);
        assert!(a.source == start);
        a.update(
            &[
                Input::Down(Point { x: 450, y: 100 }),
                Input::Up,
                Input::Key(46),
                Input::Redo,
            ],
            0,
        );
        assert!(a.source == moved);
        a.saved = moved;
        a.update(&[Input::Undo, Input::Key(49), Input::Redo], 0);
        assert!(a.redo.is_empty() && a.saved != a.source);
    }
    #[test]
    fn bounded_history() {
        let mut a = demo();
        for _ in 0..55 {
            a.handle(&Input::Key(49)).unwrap();
        }
        assert_eq!(a.undo.len(), 50);
        for _ in 0..52 {
            a.handle(&Input::Undo).unwrap();
        }
        assert_eq!(a.redo.len(), 50);
        assert!(a.selected.unwrap() < a.source.objects.len());
    }
    #[test]
    fn only_successful_json_save_marks_clean() {
        let mut a = demo();
        let dir = std::env::temp_dir().join(format!(
            "vetorim-history-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        assert!(a.update(&[Input::Key(49)], 0).dirty);
        assert!(a.save_in(&dir, false).is_err());
        assert!(a.update(&[], 0).dirty);
        std::fs::create_dir(&dir).unwrap();
        a.save_in(&dir, true).unwrap();
        assert!(a.update(&[], 0).dirty);
        a.save_in(&dir, false).unwrap();
        assert!(!a.update(&[], 0).dirty);
        assert!(a.update(&[Input::Undo], 0).dirty);
        assert!(!a.update(&[Input::Redo], 0).dirty);
        for f in ["draft-1.json", "draft-1.vplay"] {
            std::fs::remove_file(dir.join(f)).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn layers_and_copy() {
        let mut a =
            Studio::new(Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap())
                .unwrap();
        a.selected = Some(0);
        a.handle(&Input::Key(68)).unwrap();
        let copy = &a.source.objects[1];
        assert_eq!(copy.on_click.as_deref(), Some("toggle obj1"));
        assert_eq!(a.source.objects[2].on_click.as_deref(), Some("reset ball"));
        let p = Point { x: 230, y: 270 };
        assert_eq!(a.engine.pick(p), Some(1));
        a.handle(&Input::Key(34)).unwrap();
        assert_eq!(a.selected, Some(0));
        assert_eq!(a.engine.pick(p), Some(1));
        assert_eq!(a.source.objects[1].id, "ball");
        a.handle(&Input::Key(34)).unwrap();
        assert_eq!(a.undo.len(), 2);
        a.handle(&Input::Undo).unwrap();
        assert_eq!(a.selected, Some(1));
        a.handle(&Input::Redo).unwrap();
        assert_eq!(a.selected, Some(0));
        a.handle(&Input::Key(33)).unwrap();
        assert_eq!(a.selected, Some(1));
        a.selected = Some(2);
        a.handle(&Input::Key(68)).unwrap();
        assert_eq!(a.source.objects[3].on_click.as_deref(), Some("reset ball"));
    }
    #[test]
    fn copy_roundtrip() {
        let mut a = demo();
        a.selected = a.source.objects.iter().position(|o| o.id == "sun");
        a.handle(&Input::Key(68)).unwrap();
        a.handle(&Input::Key(34)).unwrap();
        let f = std::env::temp_dir().join(format!(
            "vetorim-copy-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        a.source.save_new(&f).unwrap();
        let reopened = Studio::new(Scene::read(&f).unwrap()).unwrap();
        std::fs::remove_file(f).unwrap();
        assert!(reopened.source == a.source);
    }
    #[test]
    fn duplicate_at_limit() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        scene.objects[0].pos = Point {
            x: 10000,
            y: -10000,
        };
        for n in 2..511 {
            let mut o = scene.objects[1].clone();
            o.id = format!("obj{n}");
            scene.objects.push(o);
        }
        let mut a = Studio::new(scene).unwrap();
        a.selected = Some(0);
        a.handle(&Input::Key(68)).unwrap();
        assert_eq!(a.source.objects[1].pos, Point { x: 9984, y: -9984 });
        let snapshot = a.source.clone();
        assert!(a.handle(&Input::Key(68)).is_err());
        assert!(snapshot == a.source);
        assert_eq!(a.selected, Some(1));
        assert_eq!(a.undo.len(), 1);
    }
    #[test]
    fn modifier_during_gesture() {
        let mut a =
            Studio::new(Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap())
                .unwrap();
        a.selected = Some(0);
        let p = Point { x: 230, y: 270 };
        let q = Point { x: 400, y: 180 };
        a.update(
            &[
                Input::Target(p),
                Input::Key(16),
                Input::TargetDrag(q),
                Input::Up,
            ],
            0,
        );
        assert_eq!(a.undo.len(), 1);
        assert!(!a.update(&[Input::Undo], 0).dirty);
        a.update(
            &[
                Input::Down(p),
                Input::Drag(q),
                Input::Key(17),
                Input::Drag(Point { x: 415, y: 200 }),
                Input::Up,
            ],
            0,
        );
        assert_eq!(a.undo.len(), 1);
        assert!(!a.update(&[Input::Undo], 0).dirty);
    }
    #[test]
    fn append_keeps_program_and_history() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap())
                .unwrap();
        let button = Point { x: 450, y: 430 };
        let ball = Point { x: 230, y: 270 };
        s.update(
            &[
                Input::Down(button),
                Input::Up,
                Input::ShiftKey(53),
                Input::Down(ball),
                Input::Up,
            ],
            0,
        );
        let edited = s.source.clone();
        assert_eq!(
            edited.objects[1].on_click.as_deref(),
            Some("reset ball; play ball")
        );
        assert_eq!(s.selected, Some(1));
        assert!(!s.update(&[Input::Undo], 0).dirty);
        for p in [button, Point { x: 0, y: 0 }] {
            s.handle(&Input::ShiftKey(53)).unwrap();
            assert!(s.handle(&Input::Down(p)).is_err());
            assert!(s.source == s.saved);
        }
        s.update(&[Input::ShiftKey(53), Input::Key(27)], 0);
        assert!(s.choosing_action.is_none() && s.source == s.saved);
        s.update(&[Input::Redo], 0);
        assert!(s.source == edited);
        let mut data = vec![];
        edited.write_to(&mut data).unwrap();
        let reopened = Scene::parse(&data).unwrap();
        assert!(edited == reopened);
        let mut player = load(&reopened).unwrap();
        s.update(&[Input::Key(32)], 1200);
        player.advance(1200);
        player.click(button);
        player.advance(600);
        let preview = s.update(&[Input::Down(button), Input::Up], 600);
        assert_eq!(preview.figures[0].pos.x, 400);
        assert_eq!(preview.figures[0].pos, player.frame()[0].pos);
    }
    #[test]
    fn append_guard_and_duplicate() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/empty.json")).unwrap())
                .unwrap();
        let center = Point { x: 450, y: 270 };
        s.update(&[Input::Key(50)], 0);
        assert!(s.handle(&Input::ShiftKey(52)).is_err());
        s.update(&[Input::Key(71), Input::Key(65)], 0);
        assert!(s.handle(&Input::ShiftKey(52)).is_err());
        assert_eq!(
            s.source.objects[0].on_click.as_deref(),
            Some("collect obj1")
        );
        s.update(
            &[
                Input::Key(48),
                Input::Key(55),
                Input::Down(center),
                Input::Up,
            ],
            0,
        );
        for _ in 1..16 {
            s.update(&[Input::ShiftKey(53), Input::Down(center), Input::Up], 0);
        }
        let full = s.source.clone();
        assert_eq!(
            full.objects[0]
                .on_click
                .as_ref()
                .unwrap()
                .split(';')
                .count(),
            16
        );
        assert!(s.handle(&Input::ShiftKey(54)).is_err());
        assert!(s.source == full && s.choosing_action.is_none());
        s.handle(&Input::Key(68)).unwrap();
        let copy = s.source.objects[1].on_click.as_ref().unwrap();
        assert_eq!(copy.matches("obj2").count(), 16);
        assert!(!copy.contains("obj1"));
    }
    #[test]
    fn ordered_click_program() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/duet.json")).unwrap())
                .unwrap();
        let mut e =
            Engine::new(Scene::parse(include_bytes!("../../../examples/duet.vplay")).unwrap())
                .unwrap();
        s.update(&[Input::Key(32)], 500);
        e.advance(500);
        for (x, ms, red, green) in [
            (560, 500, 420, 420),
            (340, 0, 60, 780),
            (340, 1000, 780, 60),
        ] {
            let p = Point { x, y: 410 };
            e.click(p);
            e.advance(ms);
            let frame = s.update(&[Input::Down(p), Input::Up], ms);
            for (i, target) in [(2, red), (3, green)] {
                assert_eq!(frame.figures[i].pos.x, target);
                assert_eq!(frame.figures[i].pos, e.frame()[i].pos);
            }
        }
        let mut bad = s.source.clone();
        for target in ["laneA", "missing"] {
            bad.objects[4].on_click = Some(format!("play coral; reset {target}"));
            assert!(load(&bad).err().unwrap().contains("instruction 2"));
        }
    }
    #[test]
    fn bind_buttons_and_play_export() {
        let button = Point { x: 450, y: 430 };
        let ball = Point { x: 230, y: 270 };
        for (key, op, expected) in [
            (52, "toggle", 400),
            (53, "play", 620),
            (54, "pause", 400),
            (55, "reset", 180),
        ] {
            let mut s =
                Studio::new(Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap())
                    .unwrap();
            s.update(
                &[
                    Input::Down(button),
                    Input::Up,
                    Input::Key(48),
                    Input::Key(key),
                    Input::Down(ball),
                    Input::Up,
                ],
                0,
            );
            assert_eq!(s.selected, Some(1));
            assert_eq!(s.source.objects[1].on_click, Some(format!("{op} ball")));
            let mut bytes = Vec::new();
            s.source.write_to(&mut bytes).unwrap();
            let source = Scene::parse(&bytes).unwrap();
            assert!(source == s.source);
            bytes.clear();
            source
                .compile(vetorim_compiler::compile)
                .unwrap()
                .write_to(&mut bytes)
                .unwrap();
            let mut player = Engine::new(Scene::parse(&bytes).unwrap()).unwrap();
            s.update(&[Input::Key(32)], 600);
            player.advance(600);
            if op == "play" {
                let center = Point { x: 450, y: 270 };
                s.update(&[Input::Down(center), Input::Up], 0);
                player.click(center);
            }
            player.click(button);
            player.advance(600);
            let frame = s.update(&[Input::Down(button), Input::Up], 600);
            assert_eq!(frame.figures[0].pos.x, expected);
            assert_eq!(player.frame()[0].pos, frame.figures[0].pos);
        }
    }
    #[test]
    fn binding_is_transactional() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap())
                .unwrap();
        let button = Point { x: 450, y: 430 };
        let ball = Point { x: 230, y: 270 };
        s.update(&[Input::Down(button), Input::Up], 0);
        assert!(s.handle(&Input::Key(52)).is_err());
        assert!(s.source == s.saved && s.choosing_action.is_none());
        s.update(
            &[
                Input::Key(48),
                Input::Key(52),
                Input::Down(ball),
                Input::Up,
                Input::Undo,
            ],
            0,
        );
        let cleared = s.source.clone();
        assert!(cleared.objects[1].on_click.is_none());
        for p in [button, Point { x: 0, y: 0 }] {
            s.handle(&Input::Key(53)).unwrap();
            assert!(s.handle(&Input::Down(p)).is_err());
            assert!(s.source == cleared && s.choosing_action.is_none());
        }
        s.update(
            &[
                Input::Key(54),
                Input::Key(27),
                Input::Key(55),
                Input::Key(32),
                Input::Key(32),
            ],
            0,
        );
        assert!(s.choosing_action.is_none() && s.source == cleared);
        s.update(&[Input::Redo], 0);
        assert_eq!(s.source.objects[1].on_click.as_deref(), Some("toggle ball"));
        assert!(s.handle(&Input::Key(71)).is_err());
        s.update(&[Input::Key(48), Input::Key(71)], 0);
        assert_eq!(
            s.source.objects[1].on_click.as_deref(),
            Some("collect resetButton")
        );
        assert!(s.handle(&Input::Key(53)).is_err());
    }
    #[test]
    fn weighted_edit_history() {
        let source = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let i = source.objects.iter().position(|o| o.id == "probe").unwrap();
        let mut s = Studio::new(source).unwrap();
        s.select_layer(i).unwrap();
        let f = s.update(&[Input::Key(74), Input::Key(57), Input::ShiftKey(57)], 0);
        assert!(f.status.contains("Weight 2") && f.status.contains("Return 2"));
        let weighted = s.source.clone();
        assert_eq!(
            weighted.objects[i].motion.as_ref().unwrap().weights,
            [1, 2, 1, 2]
        );
        s.update(&[Input::Undo, Input::Undo], 0);
        assert!(s.source == s.saved);
        assert!(s.handle(&Input::Key(56)).is_err());
        s.update(&[Input::Redo, Input::Redo], 0);
        assert!(s.source == weighted);
        s.update(
            &[
                Input::Key(75),
                Input::Target(Point { x: 200, y: 200 }),
                Input::Up,
            ],
            0,
        );
        assert_eq!(
            s.source.objects[i].motion.as_ref().unwrap().weights,
            [1, 2, 1, 1, 2]
        );
        s.update(&[Input::Key(8)], 0);
        assert!(s.source == weighted);
        let mut data = vec![];
        s.source.write_to(&mut data).unwrap();
        let reopened = Scene::parse(&data).unwrap();
        assert!(reopened == weighted);
        let mut player = load(&reopened).unwrap();
        player.advance(800);
        let frame = s.update(&[Input::Key(32), Input::Key(57), Input::ShiftKey(57)], 800);
        assert_eq!(frame.figures[i].pos, Point { x: 426, y: 71 });
        assert_eq!(player.world_pos(i), Some(frame.figures[i].pos));
        assert!(s.source == weighted);
    }
    #[test]
    fn placement_retains_destination() {
        let scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let i = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        let mut s = Studio::new(scene).unwrap();
        s.select_layer(i).unwrap();
        let moved = s.update(&[Input::Key(74), Input::ShiftKey(37)], 0);
        assert_eq!(moved.active_point, Some(Point { x: 755, y: 270 }));
        let centered = s.update(&[Input::Key(36)], 0);
        assert!(centered.status.contains("Stop 2"));
        assert_eq!(centered.active_point, Some(Point { x: 1062, y: 270 }));
        assert_eq!(s.active_stop, Some(1));
        let changed = s.update(&[Input::Target(Point { x: 600, y: 200 }), Input::Up], 0);
        assert_eq!(changed.active_point, Some(Point { x: 600, y: 200 }));
        let m = s.source.objects[i].motion.as_ref().unwrap();
        assert_eq!(
            m.waypoints,
            [Point { x: 150, y: -70 }, Point { x: 306, y: 175 }]
        );
        s.update(&[Input::Undo], 0);
        assert!(s.active_stop.is_none());
        s.update(&[Input::Key(74), Input::Key(9)], 0);
        assert!(s.active_stop.is_none());
    }
    #[test]
    fn choose_intermediate_stop() {
        let scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let i = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        let mut s = Studio::new(scene).unwrap();
        s.select_layer(i).unwrap();
        let last = Point { x: 450, y: 445 };
        let first = Point { x: 450, y: 95 };
        assert_eq!(s.update(&[], 0).active_point, Some(last));
        assert_eq!(s.update(&[Input::Key(76)], 0).active_point, Some(first));
        assert_eq!(s.update(&[Input::Key(27)], 0).active_point, Some(last));
        let f = s.update(&[Input::Key(74)], 0);
        assert_eq!(f.active_point, Some(Point { x: 756, y: 270 }));
        assert!(f.status.contains("Stop 2/3") && !f.dirty);
        let p = Point { x: 680, y: 150 };
        let f = s.update(&[Input::Target(first), Input::TargetDrag(p), Input::Up], 0);
        assert_eq!(f.active_point, Some(p));
        assert_eq!(s.undo.len(), 1);
        let mut expected = s.saved.clone();
        expected.objects[i].motion.as_mut().unwrap().waypoints[0] = Point { x: 536, y: -120 };
        assert!(s.source == expected);
        assert!(!s.update(&[Input::Undo], 0).dirty);
        s.update(&[Input::Redo], 0);
        assert!(s.source == expected);
        let mut encoded = vec![];
        expected
            .compile(vetorim_compiler::compile)
            .unwrap()
            .write_to(&mut encoded)
            .unwrap();
        let mut player = Engine::new(Scene::parse(&encoded).unwrap()).unwrap();
        player.advance(2400);
        let preview = s.update(&[Input::Key(32)], 2400);
        assert!(preview.active_point.is_none() && preview.path.is_none());
        assert_eq!(preview.figures[i].pos, Point { x: 656, y: 126 });
        assert_eq!(player.world_pos(i), Some(preview.figures[i].pos));
        let added = s.update(
            &[
                Input::Key(32),
                Input::Key(74),
                Input::Key(75),
                Input::Target(first),
                Input::TargetDrag(last),
                Input::Up,
            ],
            0,
        );
        assert_eq!(added.active_point, Some(last));
        assert_eq!(s.stop_count().unwrap(), 4);
        s.update(&[Input::Key(74), Input::Key(9)], 0);
        assert!(s.active_stop.is_none());
    }
    #[test]
    fn waypoint_history_and_export() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap())
                .unwrap();
        let a = Point { x: 230, y: 270 };
        let b = Point { x: 670, y: 270 };
        let c = Point { x: 340, y: 90 };
        s.update(
            &[Input::Down(a), Input::Up, Input::Key(75), Input::Key(27)],
            0,
        );
        assert!(!s.adding_point);
        assert!(s.undo.is_empty());
        let frame = s.update(
            &[
                Input::Key(75),
                Input::Target(a),
                Input::TargetDrag(c),
                Input::Up,
            ],
            0,
        );
        assert_eq!(frame.path, Some(vec![a, b, c, a]));
        assert_eq!(s.undo.len(), 1);
        assert!(!s.update(&[Input::Undo], 0).dirty);
        s.update(
            &[Input::Redo, Input::Key(39), Input::Key(39), Input::Key(39)],
            0,
        );
        let mut bytes = Vec::new();
        s.source.write_to(&mut bytes).unwrap();
        let decoded = Scene::parse(&bytes).unwrap();
        assert!(decoded == s.source);
        bytes.clear();
        decoded
            .compile(vetorim_compiler::compile)
            .unwrap()
            .write_to(&mut bytes)
            .unwrap();
        let mut player = Engine::new(Scene::parse(&bytes).unwrap()).unwrap();
        s.update(&[Input::Key(32)], 0);
        for expected in [b, c, a] {
            player.advance(900);
            let f = s.update(&[], 900);
            assert!(f.path.is_none());
            assert_eq!(f.figures[0].pos, player.frame()[0].pos);
            assert_eq!(
                player.frame()[0].pos.offset(Point { x: 50, y: 50 }),
                expected
            );
        }
        assert_eq!(
            s.update(&[Input::Key(32), Input::Key(8)], 0).path,
            Some(vec![a, b])
        );
        assert_eq!(s.update(&[Input::Undo], 0).path, Some(vec![a, b, c, a]));
    }
    #[test]
    fn undo_mid_append_ignores_mouse_moves_until_a_new_press() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap())
                .unwrap();
        s.selected = Some(0);
        let p = Point { x: 420, y: 150 };
        let q = Point { x: 120, y: 375 };
        s.update(&[Input::Key(75), Input::Target(p)], 0);
        let appended = s.source.clone();
        assert!(appended != s.saved);
        let f = s.update(
            &[
                Input::Undo,
                Input::TargetDrag(q),
                Input::TargetDrag(p),
                Input::Up,
            ],
            0,
        );
        assert!(!f.dirty && s.source == s.saved);
        s.update(&[Input::Redo], 0);
        assert!(s.source == appended);
        s.update(&[Input::Target(q), Input::Up], 0);
        assert!(s.source != appended);
    }
    #[test]
    fn waypoint_limits() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap())
                .unwrap();
        s.selected = Some(0);
        for i in 0..15 {
            s.update(
                &[
                    Input::Key(75),
                    Input::Target(Point { x: i, y: i }),
                    Input::Up,
                ],
                0,
            );
        }
        let snapshot = s.source.clone();
        assert!(s.handle(&Input::Key(75)).is_err());
        assert!(!s.adding_point && snapshot == s.source);
        let mut invalid = snapshot;
        invalid.objects[0]
            .motion
            .as_mut()
            .unwrap()
            .waypoints
            .push(Point::default());
        assert!(load(&invalid).is_err());
        let points = &mut invalid.objects[0].motion.as_mut().unwrap().waypoints;
        points.pop();
        points[0].x = -10001;
        assert!(load(&invalid).is_err());
    }
    #[test]
    fn trajectory() {
        let mut a =
            Studio::new(Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap())
                .unwrap();
        let start = Point { x: 230, y: 270 };
        let end = Point { x: 410, y: 120 };
        let frame = a.update(
            &[
                Input::Down(start),
                Input::Up,
                Input::Target(start),
                Input::TargetDrag(end),
                Input::Up,
            ],
            0,
        );
        assert_eq!(frame.path, Some(vec![start, end]));
        assert_eq!(a.undo.len(), 1);
        a.update(&[Input::Undo], 0);
        assert!(a.source == a.saved);
        a.update(&[Input::Redo, Input::Key(37), Input::Key(65)], 0);
        let f = std::env::temp_dir().join(format!(
            "vetorim-track-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        a.source.save_new(&f).unwrap();
        let scene = Scene::read(&f)
            .unwrap()
            .compile(vetorim_compiler::compile)
            .unwrap();
        std::fs::remove_file(f).unwrap();
        let mut player = Engine::new(scene).unwrap();
        player.advance(1150);
        assert_eq!(player.frame()[0].pos.x, 180);
        player.click(start);
        player.advance(1150);
        assert_eq!(player.frame()[0].pos, Point { x: 360, y: 70 });
        player.advance(1150);
        assert_eq!(player.frame()[0].pos.x, 180);
        assert!(a.update(&[Input::Key(32)], 0).path.is_none());
    }
    #[test]
    fn period_bounds() {
        let mut a = demo();
        a.selected = a.source.objects.iter().position(|o| o.id == "sun");
        let i = a.selected.unwrap();
        for (v, k) in [(100, 37), (3600000, 39)] {
            a.source.objects[i].motion.as_mut().unwrap().period_ms = v;
            a.handle(&Input::Key(k)).unwrap();
            assert_eq!(a.source.objects[i].motion.as_ref().unwrap().period_ms, v);
            assert!(a.undo.is_empty());
        }
    }
    #[test]
    fn create_and_collect_stacked() {
        let mut a =
            Studio::new(Scene::parse(include_bytes!("../../../examples/empty.json")).unwrap())
                .unwrap();
        a.update(
            &[
                Input::Key(50),
                Input::Key(71),
                Input::Key(65),
                Input::Key(68),
            ],
            0,
        );
        assert_eq!(
            a.source.objects[1].on_click.as_deref(),
            Some("collect obj2")
        );
        let original = a.source.clone();
        let p = Point { x: 460, y: 280 };
        a.update(&[Input::Key(32), Input::Down(p)], 0);
        assert_eq!(a.engine.pick(p), Some(0));
        assert_eq!(a.engine.score(), (1, 2));
        a.update(&[Input::Down(p), Input::Down(p)], 0);
        assert!(a.engine.won());
        assert!(a.engine.frame().is_empty());
        a.update(&[Input::Key(32)], 0);
        assert!(a.source == original);
        assert_eq!(a.engine.frame().len(), 2);
        assert!(a.update(&[Input::Key(71)], 0).dirty);
        assert!(a.source.objects[1].on_click.is_none());
    }
    #[test]
    fn collect_cannot_remove_another_object() {
        let mut a = demo();
        a.selected = a.source.objects.iter().position(|o| o.id == "sun");
        assert!(a.handle(&Input::Key(71)).is_err());
        assert!(a.saved == a.source);
        a.source.objects[0].on_click = Some("collect sun".into());
        assert!(load(&a.source).is_err());
        let mut scene = a.saved.compile(vetorim_compiler::compile).unwrap();
        scene.objects[0].code = Some(vetorim_compiler::compile("collect sun").unwrap());
        assert!(Engine::new(scene).is_err());
    }
    #[test]
    fn finish_game_in_studio_and_player() {
        let mut a =
            Studio::new(Scene::parse(include_bytes!("../../../examples/fireflies.json")).unwrap())
                .unwrap();
        let mut player =
            Engine::new(Scene::parse(include_bytes!("../../../examples/fireflies.vplay")).unwrap())
                .unwrap();
        let snapshot = |e: &Engine| {
            e.frame()
                .iter()
                .map(|s| (s.pos, s.size, s.shape, s.rgb))
                .collect::<Vec<_>>()
        };
        let start = snapshot(&player);
        a.update(&[Input::Key(32)], 0);
        for step in 1..=6 {
            a.update(&[], 371);
            player.advance(371);
            assert_eq!(snapshot(&a.engine), snapshot(&player));
            let mut p = player
                .frame()
                .iter()
                .rev()
                .find(|f| f.rgb == 0xffcf43)
                .unwrap()
                .pos;
            p.x += 23;
            p.y += 23;
            a.update(&[Input::Down(p)], 0);
            player.click(p);
            assert_eq!(a.engine.score(), (step, 6));
            assert_eq!(a.engine.game_status(), player.game_status());
        }
        assert!(player.won());
        let status = player.game_status();
        player.advance(10000);
        assert_eq!(status, player.game_status());
        a.update(&[Input::Key(82)], 0);
        player.restart();
        assert_eq!(start, snapshot(&player));
        assert_eq!(start, snapshot(&a.engine));
        assert_eq!(player.score(), (0, 6));
    }
    #[test]
    fn edited_game_roundtrip_with_save_notice() {
        let dir = std::env::temp_dir().join(format!(
            "vetorim-game-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let mut original =
            Studio::new(Scene::parse(include_bytes!("../../../examples/fireflies.json")).unwrap())
                .unwrap();
        original.update(
            &[
                Input::Down(Point { x: 67, y: 118 }),
                Input::Up,
                Input::Key(67),
                Input::Key(32),
            ],
            0,
        );
        assert!(original.source != original.saved);
        original.message = original.save_in(&dir, false).unwrap();
        let source = dir.join("draft-1.json");
        let mut reopened = Studio::new(Scene::read(&source).unwrap()).unwrap();
        reopened.update(&[Input::Key(32)], 0);
        reopened.message = reopened.save_in(&dir, true).unwrap();
        let output = dir.join("draft-1.vplay");
        let mut player = Engine::new(Scene::read(&output).unwrap()).unwrap();
        std::fs::remove_file(source).unwrap();
        std::fs::remove_file(output).unwrap();
        std::fs::remove_dir(dir).unwrap();
        let snapshot = |e: &Engine| {
            e.frame()
                .iter()
                .map(|s| (s.pos, s.size, s.shape, s.rgb))
                .collect::<Vec<_>>()
        };
        let initial = snapshot(&player);
        for step in 1..=6 {
            player.advance(150);
            let f = player.frame().pop().unwrap();
            let p = Point {
                x: f.pos.x + 23,
                y: f.pos.y + 23,
            };
            player.click(p);
            for s in [&mut original, &mut reopened] {
                s.update(&[], 150);
                let frame = s.update(&[Input::Down(p)], 0);
                assert_eq!(s.engine.score(), (step, 6));
                assert_eq!(snapshot(&s.engine), snapshot(&player));
                assert!(frame.status.contains(&player.game_status().unwrap()));
            }
        }
        assert!(player.won());
        player.restart();
        assert_eq!(snapshot(&player), initial);
        for s in [&mut original, &mut reopened] {
            s.update(&[Input::Key(82)], 0);
            assert_eq!(snapshot(&s.engine), initial);
            assert_eq!(s.engine.game_status(), player.game_status());
        }
    }
    fn balloon() -> Studio {
        Studio::new(Scene::parse(include_bytes!("../../../examples/balloon.json")).unwrap())
            .unwrap()
    }
    #[test]
    fn nested_clocks_and_clicks() {
        let mut s = balloon();
        let mut player =
            Engine::new(Scene::parse(include_bytes!("../../../examples/balloon.vplay")).unwrap())
                .unwrap();
        let find = |name: &str| s.source.objects.iter().position(|o| o.id == name).unwrap();
        let panel_index = find("panel");
        let (body, basket, badge) = (find("envelope"), find("basket"), find("badge"));
        s.update(&[Input::Key(32)], 0);
        let panel = Point { x: 185, y: 158 };
        assert_eq!(s.engine.pick(panel), Some(panel_index));
        for e in [&mut s.engine, &mut player] {
            e.click(panel);
            e.advance(800);
            assert_eq!(e.world_pos(body), Some(Point { x: 100, y: 82 }));
            assert_eq!(e.world_pos(basket), Some(Point { x: 150, y: 298 }));
            assert_eq!(e.world_pos(badge), Some(Point { x: 174, y: 304 }));
            let p = Point { x: 185, y: 315 };
            assert_eq!(e.pick(p), Some(badge));
            e.click(p);
            e.click(panel);
            e.advance(4100);
            assert_eq!(e.world_pos(body), Some(Point { x: 564, y: 142 }));
            assert_eq!(e.world_pos(badge), Some(Point { x: 638, y: 364 }));
            assert_eq!(e.pick(Point { x: 649, y: 375 }), Some(badge));
        }
    }
    #[test]
    fn duplicate_near_stage_edge() {
        let mut source = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        source.objects[0].pos = Point { x: 850, y: 490 };
        let child = &mut source.objects[1];
        child.parent = Some("ball".into());
        child.pos = Point { x: 40, y: 40 };
        child.size = Point { x: 10, y: 10 };
        let mut s = Studio::new(source).unwrap();
        s.update(
            &[
                Input::Down(Point { x: 895, y: 535 }),
                Input::Up,
                Input::Key(68),
            ],
            0,
        );
        assert_eq!(s.selected, Some(2));
        assert_eq!(s.engine.world_pos(2), Some(Point { x: 874, y: 514 }));
        assert_eq!(s.engine.pick(Point { x: 879, y: 519 }), Some(2));
        assert!(!s.update(&[Input::Undo], 0).dirty);
    }
    #[test]
    fn parent_edit_and_restore() {
        let mut s = balloon();
        let p = Point { x: 185, y: 309 };
        let i = s.engine.pick(p).unwrap();
        let world = s.engine.world_pos(i);
        s.update(&[Input::Down(p), Input::Up, Input::Key(85)], 0);
        assert!(s.source.objects[i].parent.is_none());
        assert_eq!(world, s.engine.world_pos(i));
        s.update(
            &[
                Input::Key(80),
                Input::Down(Point { x: 158, y: 322 }),
                Input::Up,
            ],
            0,
        );
        assert_eq!(s.source.objects[i].parent.as_deref(), Some("basket"));
        assert_eq!(world, s.engine.world_pos(i));
        assert!(s.source == s.saved);
        s.update(&[Input::Undo], 0);
        assert!(s.source.objects[i].parent.is_none());
        s.update(
            &[
                Input::Redo,
                Input::Down(p),
                Input::Drag(Point { x: 200, y: 300 }),
                Input::Up,
            ],
            0,
        );
        assert_eq!(s.engine.world_pos(i), Some(Point { x: 189, y: 289 }));
        let frame = s.update(
            &[
                Input::Key(65),
                Input::Target(Point { x: 300, y: 200 }),
                Input::Up,
            ],
            0,
        );
        assert_eq!(
            frame.path,
            Some(vec![Point { x: 200, y: 300 }, Point { x: 300, y: 200 }])
        );
    }
    #[test]
    fn hierarchy_rejects_broken_edits() {
        let mut s = balloon();
        let i = s
            .source
            .objects
            .iter()
            .position(|o| o.id == "envelope")
            .unwrap();
        let j = s
            .source
            .objects
            .iter()
            .position(|o| o.id == "badge")
            .unwrap();
        s.selected = Some(i);
        assert!(s.reparent(Some(j)).is_err());
        assert!(s.reparent(Some(i)).is_err());
        assert!(s.handle(&Input::Key(46)).is_err());
        assert!(s.source == s.saved);
        assert!(s.undo.is_empty());
        s.source.objects[i].on_click = Some("collect envelope".into());
        assert!(load(&s.source).is_err());
    }
    #[test]
    fn parent_after_child_roundtrip() {
        let mut s = balloon();
        s.source.objects.reverse();
        let index = s
            .source
            .objects
            .iter()
            .position(|o| o.id == "badge")
            .unwrap();
        let dir = std::env::temp_dir().join(format!(
            "vetorim-hierarchy-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        s.save_in(&dir, false).unwrap();
        let json = dir.join("draft-1.json");
        let mut reopened = Studio::new(Scene::read(&json).unwrap()).unwrap();
        reopened.save_in(&dir, true).unwrap();
        let out = dir.join("draft-1.vplay");
        let player = Engine::new(Scene::read(&out).unwrap()).unwrap();
        assert_eq!(player.world_pos(index), Some(Point { x: 174, y: 298 }));
        assert_eq!(player.world_pos(index), reopened.engine.world_pos(index));
        std::fs::remove_file(json).unwrap();
        std::fs::remove_file(out).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    fn demo() -> Studio {
        Studio::new(Scene::parse(DEMO).unwrap()).unwrap()
    }
    #[test]
    fn recovery_warning_preserves_preview_state() {
        for game in [false, true] {
            let mut s =
                Studio::new(Scene::parse(include_bytes!("../../../examples/empty.json")).unwrap())
                    .unwrap();
            s.update(&[Input::Key(50)], 0);
            if game {
                s.update(&[Input::Key(71)], 0);
            }
            let f = s.update(&[Input::Key(32), Input::Key(78)], 999);
            assert!(f.dirty);
            let warning = s.recovery_warning("access denied");
            assert!(warning.contains("PAUSED") && warning.contains("Recovery failed"));
            if game {
                assert!(warning.contains("0/1") && warning.contains("0.10 s"));
            } else {
                assert!(warning.contains("100 ms"));
            }
        }
    }
    #[test]
    fn inspect_game_from_zero_after_victory() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/empty.json")).unwrap())
                .unwrap();
        let click = Input::Down(Point { x: 450, y: 270 });
        s.update(
            &[
                Input::Key(50),
                Input::Key(71),
                Input::Key(65),
                Input::Key(32),
            ],
            0,
        );
        let source = s.source.clone();
        let edits = s.undo.len();
        s.update(&[click], 500);
        assert!(s.engine.won());
        let f = s.update(&[Input::Key(66), click], 900);
        assert!(f.dirty && f.status.contains("PAUSED") && f.status.contains("0/1"));
        assert_eq!(s.engine.elapsed_ms(), 0);
        s.update(&[Input::Key(78)], 500);
        assert_eq!(s.engine.elapsed_ms(), 100);
        s.update(&[Input::Key(66), Input::Key(70)], 999);
        assert!(!s.paused && s.engine.elapsed_ms() == 0);
        s.update(&[click], 500);
        assert!(s.engine.won() && s.source == source && s.undo.len() == edits);
    }
    #[test]
    fn step_weighted_preview() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let i = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        scene.objects[i].motion.as_mut().unwrap().weights = vec![1, 2, 1, 2];
        let mut s = Studio::new(scene.clone()).unwrap();
        s.update(&[Input::Key(66), Input::Key(70), Input::Key(78)], 700);
        assert!(!s.paused && s.engine.elapsed_ms() == 0);
        s.update(&[Input::Key(32)], 407);
        let start = s.update(&[Input::Key(66)], 999);
        assert!(s.paused && s.engine.elapsed_ms() == 0 && !start.dirty);
        assert_eq!(start.figures[i].pos, scene.objects[i].pos);
        s.update(&[Input::Key(78)], 999);
        let f = s.update(&[Input::Key(78); 7], 999);
        assert!(f.status.contains("800 ms") && f.status.contains("PAUSED"));
        assert_eq!(f.figures[i].pos, Point { x: 426, y: 71 });
        s.update(&[Input::Key(32)], 900);
        assert!(!s.paused && s.engine.elapsed_ms() == 0);
        assert!(s.undo.is_empty() && s.redo.is_empty() && s.source == scene && s.saved == scene);
    }
    #[test]
    fn pause_game_preview() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/empty.json")).unwrap())
                .unwrap();
        let click = Input::Down(Point { x: 450, y: 270 });
        s.update(&[Input::Key(50), Input::Key(71), Input::Key(32)], 230);
        s.update(&[Input::Key(70), click], 900);
        let f = s.update(&[click], 900);
        assert!(f.status.contains("0/1") && f.status.contains("PAUSED") && f.dirty);
        assert_eq!(s.engine.elapsed_ms(), 230);
        s.update(&[Input::Key(78), Input::Key(70)], 900);
        s.update(&[], 20);
        let f = s.update(&[click, Input::Key(78), Input::Key(70)], 900);
        assert!(s.engine.won() && !s.paused && f.status.contains("1/1"));
        assert_eq!(s.engine.elapsed_ms(), 350);
        s.update(&[Input::Key(82)], 900);
        assert!(!s.engine.won() && s.engine.elapsed_ms() == 0);
        s.update(&[Input::Key(78), Input::Key(82)], 900);
        assert!(!s.paused && s.engine.elapsed_ms() == 0);
    }
    #[test]
    fn edit_preview_click() {
        let mut app = demo();
        app.update(
            &[
                Input::Key(50),
                Input::Down(Point { x: 450, y: 270 }),
                Input::Drag(Point { x: 150, y: 260 }),
                Input::Up,
                Input::Key(65),
                Input::Key(32),
            ],
            1000,
        );
        let y = app.engine.frame().last().unwrap().pos.y;
        assert_eq!(y, 140);
        app.update(&[Input::Down(Point { x: 150, y: 180 })], 1000);
        assert_eq!(app.engine.frame().last().unwrap().pos.y, y);
        app.update(&[Input::Key(32)], 0);
        assert_eq!(app.engine.frame().last().unwrap().pos.y, 220);
    }
    #[test]
    fn player_matches_preview() {
        let mut app = demo();
        let mut player =
            Engine::new(Scene::parse(include_bytes!("../../../examples/lake.vplay")).unwrap())
                .unwrap();
        app.handle(&Input::Key(32)).unwrap();
        for ms in [3250, 100, 430, 1145] {
            let p = Point { x: 450, y: 395 };
            app.engine.click(p);
            player.click(p);
            app.engine.advance(ms);
            player.advance(ms);
            let snapshot = |e: &Engine| {
                e.frame()
                    .iter()
                    .map(|s| (s.pos, s.size, s.shape, s.rgb))
                    .collect::<Vec<_>>()
            };
            assert_eq!(snapshot(&app.engine), snapshot(&player));
        }
    }
    #[test]
    fn invalid_reference_is_rejected() {
        let mut app = demo();
        app.selected = app.source.objects.iter().position(|o| o.id == "sun");
        assert!(app.handle(&Input::Key(46)).is_err());
        assert!(load(&app.source).is_ok());
    }
    #[test]
    fn reject_invalid_data() {
        for field in ["color", "id", "pos"] {
            let mut s = demo().source;
            let o = &mut s.objects[0];
            if field == "color" {
                o.color = "#00000Z".into()
            } else if field == "id" {
                o.id = "sun".into()
            } else {
                o.pos.x = 12000
            }
            assert!(load(&s).is_err());
        }
    }
}
