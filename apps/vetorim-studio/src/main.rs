mod bindings;
#[cfg(any(target_os = "linux", target_os = "macos", test))]
mod browser;
mod components;
mod groups;
mod image;
mod lettering;
mod menus;
mod opacity;
mod pen;
mod preview3d;
mod recipe;
mod recovery;
mod sound;
mod starter;
mod svg;
mod tracks;
mod transforms;
mod vertices;
mod video;
use vetorim_engine::Engine;
use vetorim_format::{Arrow, Easing, Gradient, GradientAxis, Motion, Object, Point, Scene, Shape};
use vetorim_render::{Frame, Input};

fn stationary_motion() -> Motion {
    Motion {
        delta: Point::default(),
        waypoints: vec![],
        weights: vec![],
        easing: Easing::Linear,
        period_ms: 2000,
        playing: true,
        shape_target: None,
        rotation_keys: Vec::new(),
        opacity_keys: vec![],
    }
}
const EMPTY: &[u8] = include_bytes!("../../../examples/empty.json");
const BLANK_KEY: &str = "studio:blank";
const DEMO: &[u8] = include_bytes!("../../../examples/lake.json");
type Snapshot = (Scene, Option<usize>);
#[derive(Clone, Copy)]
enum StopEdit {
    Earlier,
    Later,
    Remove,
}
#[derive(Clone, Copy)]
enum PaintTarget {
    Background,
    Fill(usize),
    End(usize, GradientAxis),
}
impl PaintTarget {
    fn label(self) -> &'static str {
        match self {
            Self::Background => "Background",
            Self::Fill(_) => "Fill",
            Self::End(_, GradientAxis::Horizontal) => "Horizontal end",
            Self::End(_, GradientAxis::Vertical) => "Vertical end",
        }
    }
    fn apply(self, studio: &mut Studio, rgb: &str) -> Result<(), String> {
        match self {
            Self::Background => studio.set_rgb(None, rgb),
            Self::Fill(i) => studio.set_rgb(Some(i), rgb),
            Self::End(i, axis) => studio.set_gradient(i, Some((axis, rgb))),
        }
    }
}
struct Studio {
    overview: Option<tracks::Overview>,
    curve_edit: Option<opacity::Draft>,
    transforming: Option<transforms::Draft>,
    grouping: Option<groups::Draft>,
    pen: Option<pen::Pen>,
    vertices: Option<vertices::Edit>,
    #[cfg(any(target_os = "linux", target_os = "macos", test))]
    inline_colors: bool,
    #[cfg(any(target_os = "linux", target_os = "macos", test))]
    color_edit: Option<browser::ColorEdit>,
    draft_dir: std::path::PathBuf,
    #[cfg(windows)]
    controller_picker: fn() -> Result<Option<std::path::PathBuf>, String>,
    picker: fn(u32) -> Result<Option<u32>, String>,
    saved: Scene,
    recovered: bool,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    drag_start: Option<Snapshot>,
    source: Scene,
    engine: Engine,
    watch: Option<usize>,
    input_watch: bool,
    controller: Option<String>,
    controller_path: Option<std::path::PathBuf>,
    preview: bool,
    paused: bool,
    selected: Option<usize>,
    choosing_action: Option<&'static str>,
    choosing_parent: bool,
    pending_stop: Option<usize>,
    active_stop: Option<usize>,
    inspected_stop: Option<usize>,
    inspected_label: Option<usize>,
    targeting: bool,
    drag: Option<Point>,
    message: String,
}
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn render_capture(engine: &Engine) -> Result<Vec<u8>, String> {
    let mut gpu = vetorim_render::gpu::Offscreen::new()?;
    #[cfg(test)]
    println!(
        "Studio adapter: {} {:?} {:?}",
        gpu.adapter.name, gpu.adapter.device_type, gpu.adapter.backend
    );
    gpu.draw(engine.background, &engine.frame())
}
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn render_capture(_: &Engine) -> Result<Vec<u8>, String> {
    Err("Studio capture requires Windows, Linux or macOS".into())
}
fn load(source: &Scene) -> Result<Engine, String> {
    Engine::new(source.compile(vetorim_compiler::compile)?)
}
impl Studio {
    fn new(source: Scene) -> Result<Self, String> {
        Ok(Self {
            overview: None,
            curve_edit: None,
            transforming: None,
            grouping: None,
            pen: None,
            vertices: None,
            #[cfg(any(target_os = "linux", target_os = "macos", test))]
            inline_colors: false,
            #[cfg(any(target_os = "linux", target_os = "macos", test))]
            color_edit: None,
            draft_dir: std::env::current_dir().map_err(|e| e.to_string())?,
            #[cfg(windows)]
            controller_picker: vetorim_render::choose_controller,
            picker: vetorim_render::choose_color,
            saved: source.clone(),
            recovered: false,
            undo: vec![],
            redo: vec![],
            drag_start: None,
            engine: load(&source)?,
            source,
            watch: None,
            input_watch: false,
            controller: None,
            controller_path: None,
            preview: false,
            paused: false,
            selected: None,
            choosing_action: None,
            choosing_parent: false,
            pending_stop: None,
            active_stop: None,
            inspected_stop: None,
            inspected_label: None,
            targeting: false,
            drag: None,
            message: String::new(),
        })
    }
    fn link(&self, text: &str) -> Result<Scene, String> {
        Self::link_scene(&self.source, text)
    }
    fn link_scene(source: &Scene, text: &str) -> Result<Scene, String> {
        source.link_script(|objects| {
            vetorim_compiler::compile_controller(
                text,
                objects.iter().map(|o| (o.id.as_str(), o.motion.is_some())),
            )
        })
    }
    fn compile_for_playback(&self) -> Result<Scene, String> {
        match self.controller.as_deref() {
            None => self.source.compile(vetorim_compiler::compile),
            Some(text) => self.link(text),
        }
    }
    fn read_controller(path: &std::path::Path) -> Result<String, String> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let file = browser::open_regular(path)?;
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let file = {
            if !std::fs::symlink_metadata(path)
                .map_err(|e| e.to_string())?
                .is_file()
            {
                return Err("Choose a regular script file".into());
            }
            let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
            if !file.metadata().map_err(|e| e.to_string())?.is_file() {
                return Err("Choose a regular script file".into());
            }
            file
        };
        vetorim_compiler::read_script(file)
    }
    fn with_controller(mut self, path: &std::path::Path) -> Result<Self, String> {
        self.attach_controller(path)?;
        Ok(self)
    }
    fn attach_controller(&mut self, path: &std::path::Path) -> Result<(), String> {
        let path = std::path::absolute(path).map_err(|e| e.to_string())?;
        let text = Self::read_controller(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        self.link(&text)
            .map_err(|e| format!("{}:{e}", path.display()))?;
        self.controller_path = Some(path);
        self.controller = Some(text);
        self.message =
            "Controller loaded  •  F5 Reload and play  •  Space Preview  •  E Export".into();
        Ok(())
    }
    #[cfg(windows)]
    fn controller_menu(&mut self, command: Input) -> Result<(), String> {
        if self.preview
            || self.drag.is_some()
            || self.drag_start.is_some()
            || self.targeting
            || self.choosing_action.is_some()
            || self.choosing_parent
            || self.pending_stop.is_some()
        {
            return Err("Finish editing and leave preview before changing controllers".into());
        }
        if command == Input::DetachController {
            self.controller = None;
            self.controller_path = None;
            self.message = "No controller attached".into();
        } else if let Some(path) = (self.controller_picker)()? {
            if !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("vts"))
            {
                return Err("Choose a .vts controller".into());
            }
            self.attach_controller(&path)?;
        }
        Ok(())
    }
    fn reload_controller(&mut self) -> Result<(), String> {
        let path = self
            .controller_path
            .as_deref()
            .ok_or("Attach a controller first or launch with --script behavior.vts")?;
        let text = Self::read_controller(path)?;
        let engine = Engine::new(self.link(&text)?)?;
        if let Some(start) = self.drag_start.take() {
            self.remember(start);
        }
        self.drag = None;
        self.targeting = false;
        self.choosing_action = None;
        self.choosing_parent = false;
        self.pending_stop = None;
        self.active_stop = None;
        self.inspected_label = None;
        self.inspected_stop = None;
        self.controller = Some(text);
        self.engine = engine;
        self.watch = None;
        self.input_watch = false;
        self.preview = true;
        self.paused = false;
        self.message.clear();
        Ok(())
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
    #[cfg(any(target_os = "linux", target_os = "macos", test))]
    fn numbered_frame(&self, ext: &str, limit: u16) -> Result<Option<std::path::PathBuf>, String> {
        for index in 1..=limit {
            let path = self.draft_dir.join(format!("frame-{index}.{ext}"));
            // A dangling symlink also occupies a name.
            match path.symlink_metadata() {
                Ok(_) => continue,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Some(path)),
                Err(e) => return Err(e.to_string()),
            }
        }
        Err("Frame capture limit reached".into())
    }
    fn frame_path(
        &self,
        ext: &str,
        choose: impl FnOnce(&str) -> Result<Option<std::path::PathBuf>, String>,
    ) -> Result<Option<std::path::PathBuf>, String> {
        if !self.preview || !(self.paused || self.engine.finished()) {
            return Err("Pause preview with F or finish the game before capture".into());
        }
        Self::choose_path(ext, choose)
    }
    fn capture_svg(
        &self,
        choose: impl FnOnce(&str) -> Result<Option<std::path::PathBuf>, String>,
    ) -> Result<String, String> {
        let Some(path) = self.frame_path("svg", choose)? else {
            return Ok("Capture canceled".into());
        };
        vetorim_render::svg::write_new(&path, self.engine.background, &self.engine.frame())?;
        Ok(self.capture_message(&path))
    }
    fn capture_with(
        &self,
        choose: impl FnOnce(&str) -> Result<Option<std::path::PathBuf>, String>,
        render: impl FnOnce(&Engine) -> Result<Vec<u8>, String>,
    ) -> Result<String, String> {
        let Some(path) = self.frame_path("bmp", choose)? else {
            return Ok("Capture canceled".into());
        };
        vetorim_render::bitmap::validate(&path)?;
        // The temporary renderer owns its GPU state and only borrows the engine.
        let pixels =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| render(&self.engine)))
                .map_err(|_| "Frame capture failed during GPU rendering".to_string())??;
        vetorim_render::bitmap::write_new(&path, &pixels)?;
        Ok(self.capture_message(&path))
    }
    fn capture_message(&self, path: &std::path::Path) -> String {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if path.parent() == Some(self.draft_dir.as_path()) {
            return format!("Captured {}", path.file_name().unwrap().to_string_lossy());
        }
        format!("Captured {}", path.display())
    }
    fn save_to(&mut self, path: &std::path::Path, export: bool) -> Result<String, String> {
        let name = std::path::absolute(path).map_err(|e| e.to_string())?;
        let scene = if export {
            self.compile_for_playback()?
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
    fn export_folder(&self, both: bool) -> Result<String, String> {
        let prefix = if both { "release" } else { "web" };
        let scene = self.compile_for_playback()?;
        for i in 1..=9999 {
            let out = self.draft_dir.join(format!("{prefix}-{i}"));
            match out.symlink_metadata() {
                Ok(_) => continue,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.to_string()),
            }
            if both {
                vetorim_format::web::export_pair(&scene, &out)?;
                return Ok(format!("Player + web: {}", out.display()));
            }
            vetorim_format::web::export(&scene, &out)?;
            return Ok(format!("Web export: {}", out.join("index.html").display()));
        }
        Err(format!("No free {prefix} directory number"))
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
    fn offset_copy(&self, i: usize, copy: &mut Object) -> Result<(), String> {
        self.require_flat_parent(i)?;
        // Pick an offset in stage space, then apply it in parent space.
        let world = self.engine.world_pos(i).ok_or("Invalid selection")?;
        let shift = |local: i32, origin: i32, size: i32, limit: i32| {
            if origin >= limit || origin + size <= 0 {
                return (local + if origin >= limit { -16 } else { 16 }).clamp(-10000, 10000);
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
        Ok(())
    }

    fn tree_members(&self, root: usize) -> Result<Vec<usize>, String> {
        let parents = self.source.parent_indices()?;
        // The loaded scene is acyclic. Paint order is independent of ancestry.
        Ok((0..parents.len())
            .filter(|&i| std::iter::successors(Some(i), |&j| parents[j]).any(|j| j == root))
            .collect())
    }

    fn stack_tree(&mut self, front: bool) -> Result<(), String> {
        let root = self.selected.ok_or("Select a layer first")?;
        let members = self.tree_members(root)?;
        let mut inside = vec![false; self.source.objects.len()];
        for i in members {
            inside[i] = true;
        }
        // Stable partition keeps the relative order of both sets of layers.
        let mut order: Vec<_> = (0..inside.len()).collect();
        order.sort_by_key(|&i| inside[i] == front);
        if order.is_sorted() {
            return Ok(());
        }
        let selected = order
            .iter()
            .position(|&i| i == root)
            .ok_or("Invalid selection")?;
        let mut next = self.source.clone();
        let mut layers = next.objects.into_iter().map(Some).collect::<Vec<_>>();
        next.objects = order
            .into_iter()
            .map(|i| layers[i].take().unwrap())
            .collect();
        self.commit_tree(next, selected)
    }

    fn duplicate_tree(&mut self, prefix: Option<&str>) -> Result<(), String> {
        use std::collections::HashMap;
        let root = self.selected.ok_or("Select a layer first")?;
        let objects = &self.source.objects;
        let members = self.tree_members(root)?;
        let auto;
        let prefix = match prefix {
            Some(p) => p,
            None => {
                auto = (1..)
                    .map(|n| format!("copy{n}_"))
                    .find(|p| !objects.iter().any(|o| o.id.starts_with(p)))
                    .unwrap();
                &auto
            }
        };
        if !vetorim_format::valid_id(prefix) {
            return Err("Invalid copy prefix".into());
        }
        let names: HashMap<_, _> = members
            .iter()
            .map(|&i| {
                let id = objects[i].id.as_str();
                (id, format!("{prefix}{id}"))
            })
            .collect();
        let mut next = self.source.clone();
        let selected = objects.len() + members.partition_point(|&i| i < root);
        for i in members {
            let mut copy = objects[i].clone();
            copy.id = names[copy.id.as_str()].clone();
            copy.key = None;
            if i == root {
                self.offset_copy(i, &mut copy)?;
            } else {
                copy.parent = copy.parent.as_deref().map(|id| names[id].clone());
            }
            if let Some(action) = &mut copy.on_click {
                *action = vetorim_compiler::remap_targets(action, |id| {
                    names.get(id).map(String::as_str)
                })?;
            }
            next.objects.push(copy);
        }
        self.commit_tree(next, selected)
    }

    fn set_gradient(&mut self, i: usize, stop: Option<(GradientAxis, &str)>) -> Result<(), String> {
        let mut next = self.source.clone();
        next.objects[i].gradient = match stop {
            Some((axis, rgb)) => {
                if rgb.len() != 6 || !rgb.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err("Expected six hexadecimal digits RRGGBB".into());
                }
                Some(Gradient {
                    axis,
                    end: format!("#{}", rgb.to_ascii_uppercase()),
                })
            }
            None => None,
        };
        if next != self.source {
            self.commit_tree(next, i)?;
        }
        self.message = match &self.source.objects[i].gradient {
            Some(g) => format!(
                "{} {} | Shift+H axis | Shift+O solid",
                PaintTarget::End(i, g.axis).label(),
                g.end
            ),
            None => "Solid fill".into(),
        };
        Ok(())
    }

    fn set_opacity(&mut self, index: usize, value: u8) -> Result<(), String> {
        if value > 100 {
            return Err("Expected opacity from 0 through 100".into());
        }
        let mut next = self.source.clone();
        next.objects[index].opacity = value;
        self.commit_tree(next, index)?;
        self.message = format!("Opacity {value}% | [ decrease | ] increase");
        Ok(())
    }

    fn commit_tree(&mut self, next: Scene, selected: usize) -> Result<(), String> {
        let engine = load(&next)?;
        next.write_to(&mut std::io::sink())?;
        self.engine = engine;
        let previous = std::mem::replace(&mut self.source, next);
        self.remember((previous, self.selected));
        self.selected = Some(selected);
        self.active_stop = None;
        self.message.clear();
        Ok(())
    }

    #[cfg(any(windows, test))]
    fn rename_with(
        &mut self,
        choose: impl FnOnce(&str) -> Result<Option<String>, String>,
    ) -> Result<(), String> {
        if self.preview {
            return Err("Leave preview before renaming a layer".into());
        }
        let index = self.selected.ok_or("Select a layer first")?;
        let Some(id) = choose(&self.source.objects[index].id)? else {
            return Ok(());
        };
        self.rename_selected(&id)?;
        self.select_layer(index)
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
        let compiled = next.compile(vetorim_compiler::compile)?;
        next.write_to(&mut std::io::sink())?;
        compiled.write_to(&mut std::io::sink())?;
        self.engine = Engine::new(compiled)?;
        let previous = std::mem::replace(&mut self.source, next);
        self.remember((previous, self.selected));
        self.message.clear();
        Ok(())
    }
    fn reparent(&mut self, parent: Option<usize>) -> Result<(), String> {
        let i = self.selected.ok_or("Select a child first")?;
        self.require_flat_parent(i)?;
        if let Some(index) = parent {
            self.require_flat(index)?;
        }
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
        self.require_flat_parent(i)?;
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
    fn destination_ms(motion: &Motion, index: usize) -> Option<u64> {
        if index > motion.waypoints.len() || !motion.playing {
            return None;
        }
        // Include the closing leg in the denominator. Round once, with half ties up.
        let weight = |i| u64::from(motion.leg_weight(i));
        let total: u64 = (0..motion.waypoints.len() + 2).map(weight).sum();
        let arrival: u64 = (0..=index).map(weight).sum();
        let period = u64::from(motion.period_ms);
        let ms = (period * arrival + total / 2) / total;
        (ms > 0 && ms < period).then_some(ms)
    }

    fn inspect_stop(&mut self, stop: Option<usize>) -> Result<(), String> {
        let motion = self
            .selected
            .and_then(|i| self.source.objects[i].motion.as_ref())
            .ok_or("Select an animated object first")?;
        if !motion.playing {
            return Err("Enable autoplay to inspect this destination".into());
        }
        let index = stop.unwrap_or(motion.waypoints.len());
        let ms = Self::destination_ms(motion, index)
            .ok_or("Destination rounds to a loop boundary. Lengthen the period")?;
        if self
            .source
            .time_limit_ms
            .is_some_and(|limit| ms >= u64::from(limit))
        {
            return Err("Destination must come before the round ends".into());
        }
        if !self.preview && self.controller.is_some() {
            self.engine = Engine::new(self.compile_for_playback()?)?;
        } else {
            self.engine.restart();
        }
        self.engine.advance(ms);
        self.preview = true;
        self.paused = true;
        self.inspected_stop = Some(index);
        self.active_stop = None;
        self.message.clear();
        Ok(())
    }
    fn change_stop(&mut self, number: usize, edit: StopEdit) -> Result<(), String> {
        let count = self.stop_count()?;
        if !(1..=count).contains(&number) {
            return Err(format!("Expected a destination from 1 to {count}"));
        }
        let index = number - 1;
        let selected = match edit {
            StopEdit::Earlier if index == 0 => return Err("Already the first destination".into()),
            StopEdit::Later if number == count => return Err("Already the last destination".into()),
            StopEdit::Remove if count == 1 => return Err("Keep at least one destination".into()),
            StopEdit::Earlier => index - 1,
            StopEdit::Later => index + 1,
            StopEdit::Remove => index.min(count - 2),
        };
        self.edit_motion(|m| {
            // Treat delta and waypoints as a single list. The return leg has no editable stop.
            m.waypoints.insert(0, m.delta);
            match edit {
                StopEdit::Remove => {
                    m.waypoints.remove(index);
                    if !m.weights.is_empty() {
                        m.weights.remove(index);
                    }
                }
                _ => {
                    m.waypoints.swap(index, selected);
                    if !m.weights.is_empty() {
                        m.weights.swap(index, selected);
                    }
                }
            }
            m.delta = m.waypoints.remove(0);
        })?;
        self.choose_stop(selected + 1)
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
    fn game_rules(&self) -> String {
        let Some(controls) = self.engine.collection_controls() else {
            return "No targets   |   Select a shape and press G to add a collectible".into();
        };
        let goal = if self.source.collection_goal.is_some() {
            format!(
                "Fixed {} of {}",
                controls.required,
                self.engine.target_count()
            )
        } else {
            format!("All {} targets", controls.required)
        };
        let limit = self
            .source
            .time_limit_ms
            .map_or_else(|| "Untimed".into(), |ms| format!("{ms} ms"));
        let arrows = if controls.arrows.is_empty() {
            "None".into()
        } else {
            controls
                .arrows
                .iter()
                .map(|key| format!("{key:?}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        format!(
            "{goal} | {limit} | Arrows: {arrows} | Minimum clicks: {}",
            controls.minimum_pointer_collections
        )
    }
    fn set_goal(&mut self, goal: Option<u16>) -> Result<(), String> {
        let mut next = self.source.clone();
        next.collection_goal = goal;
        self.engine = load(&next)?;
        let old = std::mem::replace(&mut self.source, next);
        self.remember((old, self.selected));
        self.message = goal.map_or_else(
            || "Collect all targets   |   Shift+G   Next goal".into(),
            |n| {
                format!(
                    "Goal: {n} of {} targets   |   Shift+G   Next goal",
                    self.engine.target_count()
                )
            },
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
    fn click_details(&self) -> Result<(String, usize), String> {
        let index = self.selected.ok_or("Select a layer first")?;
        let selected = &self.source.objects[index].id;
        let mut handlers = std::collections::HashMap::new();
        let scene = if let Some(text) = &self.controller {
            self.source.link_script(|objects| {
                let located = vetorim_compiler::compile_with_locations(
                    text,
                    objects.iter().map(|o| (o.id.as_str(), o.motion.is_some())),
                )?;
                handlers = located.handlers;
                Ok(located.bindings)
            })?
        } else {
            self.compile_for_playback()?
        };
        let engine = Engine::new(scene)?;
        let Some(owner) = engine.click_owner(index) else {
            return Ok((format!("No click handler for {selected}"), 1));
        };
        let action = if let Some(location) = handlers.get(&owner.id) {
            format!("L{} {}", location.line, location.method)
        } else {
            let inline = self
                .source
                .objects
                .iter()
                .find(|o| o.id == owner.id)
                .and_then(|o| o.on_click.as_deref())
                .ok_or("Missing click action")?;
            format!(
                "Inline {}",
                inline.split_whitespace().collect::<Vec<_>>().join(" ")
            )
        };
        let arrow = owner
            .key
            .map_or_else(String::new, |key| format!(" | {key:?}"));
        let via = if owner.id == *selected {
            String::new()
        } else {
            format!(" | from {selected}")
        };
        Ok((
            format!("{action}{arrow} | owner {}{via}", owner.id),
            handlers.get(&owner.id).map_or(1, |location| location.line),
        ))
    }

    fn inspection_duration(&self) -> Option<u64> {
        let period = |i: usize| self.source.objects[i].motion.as_ref().map(|m| m.period_ms);
        self.source
            .time_limit_ms
            .or_else(|| self.selected.and_then(period))
            .or_else(|| (0..self.source.objects.len()).filter_map(period).max())
            .filter(|&ms| ms > 0)
            .map(u64::from)
    }

    fn timeline_range(&self) -> Option<(u64, u64)> {
        if !self.preview {
            return None;
        }
        let duration = self.inspection_duration()?;
        let elapsed = self.engine.elapsed_ms();
        let time = if self.source.time_limit_ms.is_some() {
            elapsed.min(duration)
        } else {
            elapsed % duration
        };
        Some((time, duration))
    }

    fn timeline_position(&self) -> Option<u16> {
        let (time, duration) = self.timeline_range()?;
        Some(((time * 1000 + duration / 2) / duration) as u16)
    }

    fn inspect_label(&mut self, previous: bool) -> Result<(), String> {
        let now = self.engine.elapsed_ms();
        let limit = self.source.time_limit_ms.map_or(u64::MAX, u64::from);
        let mut cues: Vec<_> = self
            .engine
            .frame_labels()
            .filter(|&(ms, _)| ms < limit)
            .collect();
        if cues.is_empty() {
            return Err("No reachable frame labels".into());
        }
        cues.sort_by_key(|&(ms, _)| ms);
        let n = cues.len();
        let current = self
            .inspected_label
            .filter(|&i| self.paused && cues.get(i).is_some_and(|&(ms, _)| ms == now));
        let index = if previous {
            (current.unwrap_or_else(|| cues.partition_point(|&(ms, _)| ms < now)) + n - 1) % n
        } else {
            current.map_or_else(|| cues.partition_point(|&(ms, _)| ms <= now), |i| i + 1) % n
        };
        let (ms, name) = cues[index];
        let status = format!(
            "Frame {} | {name} | {}/{n}",
            ms / vetorim_format::FRAME_MS,
            index + 1
        );
        self.seek_and_pause(ms);
        self.inspected_label = Some(index);
        self.message = status;
        Ok(())
    }
    fn seek_and_pause(&mut self, time: u64) {
        self.inspected_label = None;
        self.inspected_stop = None;
        self.engine.restart();
        self.engine.advance(time);
        self.paused = true;
        self.message.clear();
    }

    fn keyframes(&self) -> Option<vetorim_render::Keyframes> {
        if self.curve_edit.is_some() {
            return None;
        }
        let layer = self.selected?;
        let o = self.source.objects.get(layer)?;
        let m = o.motion.as_ref()?;
        Some(vetorim_render::Keyframes {
            layer,
            id: o.id.clone(),
            period: m.period_ms,
            weights: (0..m.waypoints.len() + 2)
                .map(|i| m.leg_weight(i))
                .collect(),
            active: self.active_stop.unwrap_or(m.waypoints.len()),
        })
    }

    fn preview_timeline(&self) -> Option<vetorim_render::PreviewTimeline> {
        let position = self.timeline_position()?;
        let mut destinations = Vec::new();
        if let Some(motion) = self
            .selected
            .and_then(|i| self.source.objects[i].motion.as_ref())
        {
            let duration = self.inspection_duration()?;
            for index in 0..=motion.waypoints.len() {
                if let Some(ms) = Self::destination_ms(motion, index)
                    && ms < duration
                {
                    destinations.push((index, ((ms * 1000 + duration / 2) / duration) as u16));
                }
            }
        }
        Some(vetorim_render::PreviewTimeline {
            position,
            destinations,
        })
    }

    fn handle(&mut self, input: &Input) -> Result<(), String> {
        if let Input::InspectLabel { previous } = *input {
            if !self.preview {
                return Err("Start preview with Space to inspect frame labels".into());
            }
            return self.inspect_label(previous);
        }
        if let Input::InspectDestination(index) = *input {
            if self.preview {
                return self.inspect_stop(Some(index));
            }
            return Ok(());
        }
        if matches!(input, Input::Key(114)) {
            if !self.preview
                && self.drag.is_none()
                && self.drag_start.is_none()
                && !self.targeting
                && !self.choosing_parent
                && self.choosing_action.is_none()
                && self.pending_stop.is_none()
            {
                self.message = format!(
                    "F3 | {}",
                    self.click_details()
                        .map(|(text, _)| text)
                        .unwrap_or_else(|e| e)
                );
            }
            return Ok(());
        }
        if self.message.starts_with("F3 | ")
            && !matches!(input, Input::Up | Input::Drag(_) | Input::TargetDrag(_))
        {
            self.message.clear();
        }
        if matches!(input, Input::Key(118)) {
            self.message = self.copy_project()?;
            return Ok(());
        }
        if matches!(input, Input::Key(117 | 122)) {
            self.message = self.export_folder(matches!(input, Input::Key(122)))?;
            return Ok(());
        }
        if matches!(input, Input::Key(116)) {
            if self.preview && self.controller_path.is_none() {
                return Ok(());
            }
            return self
                .reload_controller()
                .map_err(|e| format!("Reload failed: {e}"));
        }
        if let Input::ShiftDown(p) = *input
            && (self.preview || self.choosing_parent || self.choosing_action.is_some())
        {
            return self.handle(&Input::Down(p));
        }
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
        if matches!(input, Input::Capture | Input::ShiftKey(86)) {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            let destination = |ext: &str| self.numbered_frame(ext, 9999);
            #[cfg(not(any(target_os = "linux", target_os = "macos")))]
            let destination = vetorim_render::choose_output;
            self.message = if *input == Input::Capture {
                self.capture_with(destination, render_capture)?
            } else {
                self.capture_svg(destination)?
            };
            return Ok(());
        }
        if self.preview && matches!(input, Input::Key(33 | 34)) {
            return self.inspect_label(*input == Input::Key(33));
        }
        if let Input::Key(key @ (188 | 190)) | Input::ShiftKey(key @ (188 | 190)) = *input {
            if let Some((time, duration)) = self.timeline_range() {
                let step = if matches!(input, Input::ShiftKey(_)) {
                    10
                } else {
                    1
                };
                let end = duration - u64::from(self.source.time_limit_ms.is_none());
                self.seek_and_pause(if key == 188 {
                    time.saturating_sub(step)
                } else {
                    (time + step).min(end)
                });
            }
            return Ok(());
        }
        if matches!(input, Input::SeekTenth(_) | Input::SeekPermille(_)) {
            let fraction = match *input {
                Input::SeekTenth(digit) if digit < 10 => u64::from(digit) * 100,
                Input::SeekPermille(value) if value <= 1000 => u64::from(value),
                _ => return Ok(()),
            };
            if self.preview {
                let duration = self
                    .inspection_duration()
                    .ok_or("No motion or deadline to inspect")?;
                let time = if fraction == 1000 && self.source.time_limit_ms.is_none() {
                    duration - 1
                } else {
                    duration * fraction / 1000
                };
                self.seek_and_pause(time);
            }
            return Ok(());
        }
        if let Input::Key(66) = input {
            if self.preview {
                self.inspected_label = None;
                self.inspected_stop = None;
                self.engine.restart();
                self.paused = true;
                self.message.clear();
            }
            return Ok(());
        }
        if matches!(input, Input::ShiftKey(89)) {
            if self.preview {
                if self.selected.is_none() {
                    self.message = Self::SELECT_FOR_INPUT.into();
                } else {
                    self.input_watch = !self.input_watch;
                    self.watch = None;
                    self.message.clear();
                }
            }
            return Ok(());
        }
        if self.preview && matches!(input, Input::Key(89)) {
            self.input_watch = false;
            let next = self.watch.map_or(0, |i| i + 1);
            self.watch = self.engine.script_fields().nth(next).map(|_| next);
            self.message.clear();
            if next == 0 && self.watch.is_none() {
                self.message = "No script variables to watch".into();
            }
            return Ok(());
        }
        if let Input::Key(70 | 78) = input {
            if self.preview && !self.engine.finished() {
                self.inspected_label = None;
                self.inspected_stop = None;
                if self.message.starts_with("Frame ") {
                    self.message.clear();
                }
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
                    ..=57 | 65 | 67 | 68 | 69 | 71..=77 | 79..=88 | 113 | 187 | 189 | 219 | 221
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
        if self.pending_stop.is_some() && !matches!(input, Input::Target(_) | Input::Up) {
            self.pending_stop = None;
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
                let engine = if self.preview {
                    load(&self.source)?
                } else {
                    Engine::new(self.compile_for_playback()?)?
                };
                self.inspected_label = None;
                self.active_stop = self.inspected_stop.take();
                self.watch = None;
                self.input_watch = false;
                self.preview = !self.preview;
                self.paused = false;
                self.engine = engine;
                self.drag = None;
                self.message.clear();
            }
            Input::Key(82) if self.preview => {
                self.paused = false;
                self.inspected_label = None;
                self.inspected_stop = None;
                self.engine.restart();
                self.message.clear()
            }
            Input::Down(p) if self.preview && !self.paused => self.engine.click(p),
            Input::Drag(p) if self.preview && !self.paused => self.engine.drag_slider(p),
            Input::Up if self.preview => self.engine.release_slider(),
            Input::ShiftKey(k @ (83 | 69)) => {
                self.message = self.save_as(k == 69, vetorim_render::choose_output)?;
            }
            Input::Key(k @ (83 | 69)) => {
                self.message = self.save_in(&self.draft_dir.clone(), k == 69)?;
            }
            #[cfg(windows)]
            Input::SaveComponent
            | Input::InsertComponent
            | Input::AddText
            | Input::EditText
            | Input::ImportSvg
            | Input::ImportBmp
            | Input::OpenProject
            | Input::NewTemplate(_)
            | Input::AttachController
            | Input::DetachController => {
                unreachable!()
            }
            Input::SeekTenth(_)
            | Input::SeekPermille(_)
            | Input::InspectLabel { .. }
            | Input::InspectDestination(_)
            | Input::Capture
            | Input::InsertPanel
            | Input::BindPanel
            | Input::New
            | Input::Open
            | Input::Undo
            | Input::Redo => unreachable!(),
            Input::Key(key @ (74 | 76)) if !self.preview || self.inspected_stop.is_some() => {
                let n = self.stop_count()?;
                let from = self.inspected_stop.or(self.active_stop).unwrap_or(n - 1);
                let to = if key == 74 {
                    (from + n - 1) % n
                } else {
                    (from + 1) % n
                };
                if self.preview {
                    return self.inspect_stop(Some(to));
                }
                return self.choose_stop(to + 1);
            }
            _ if self.preview => {}
            Input::Key(52..=55 | 71 | 81) | Input::ShiftKey(52..=55 | 81)
                if self.controller.is_some() =>
            {
                return Err("Define behavior in the attached .vts controller".into());
            }
            #[cfg(windows)]
            Input::Key(113) => return self.rename_with(vetorim_render::choose_layer_id),
            Input::ShiftKey(66) => return self.inspect_stop(self.active_stop),
            Input::ShiftKey(key @ (67 | 78 | 80)) => {
                let i = self.selected.ok_or("Select a layer first")?;
                let parents = self.source.parent_indices()?;
                let index = match key {
                    80 => parents[i].ok_or("This layer has no parent")?,
                    67 => parents
                        .iter()
                        .rposition(|&p| p == Some(i))
                        .ok_or("This layer has no children")?,
                    // Follow Tab order, skipping layers outside this sibling set.
                    _ => (0..i)
                        .rev()
                        .chain((i + 1..parents.len()).rev())
                        .find(|&j| parents[j] == parents[i])
                        .ok_or("This layer has no siblings")?,
                };
                return self.select_layer(index);
            }
            Input::ShiftKey(68) => return self.duplicate_tree(None),
            Input::ShiftKey(k @ (33 | 34)) => return self.stack_tree(k == 33),
            Input::SelectLayer(index) => self.select_layer(index)?,
            Input::TimeMarker { index, position } => {
                let track = self.keyframes().ok_or("Select a motion track")?;
                if index >= track.weights.len() - 1 {
                    return Err("Invalid timing marker".into());
                }
                if let Some(position) = position {
                    let weights = track.retimed(index, position);
                    if weights != track.weights {
                        self.set_weights(weights)?;
                    }
                }
                self.choose_stop(index + 1)?;
                let track = self.keyframes().unwrap();
                self.message = format!(
                    "Stop {}   |   {} / {} ms   |   Drag a diamond to retime",
                    index + 1,
                    track.arrival(index),
                    track.period
                );
            }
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
            Input::ShiftKey(84) => self.message = self.game_rules(),
            Input::AllTargets => {
                if self.source.collection_goal.is_some() {
                    self.set_goal(None)?;
                }
                self.message = self.game_rules();
            }
            Input::ShiftKey(71) => {
                let count = self.engine.target_count();
                if count == 0 {
                    return Err("Add a collectible with G first".into());
                }
                let current = self.source.collection_goal.unwrap_or(0);
                let next = (usize::from(current) < count).then_some(current + 1);
                return self.set_goal(next);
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
            Input::ShiftKey(87) => return self.assign_free_arrows(),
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
            Input::ShiftKey(72 | 79) => {
                let i = self.selected.ok_or("Select a layer first")?;
                if matches!(input, Input::ShiftKey(79)) {
                    return self.set_gradient(i, None);
                }
                let g = self.source.objects[i]
                    .gradient
                    .clone()
                    .ok_or("Choose a gradient end with Shift+I first")?;
                let axis = match g.axis {
                    GradientAxis::Horizontal => GradientAxis::Vertical,
                    GradientAxis::Vertical => GradientAxis::Horizontal,
                };
                return self.set_gradient(i, Some((axis, &g.end[1..])));
            }
            Input::Key(73 | 79) | Input::ShiftKey(73) => {
                let (target, current) = if matches!(input, Input::Key(79)) {
                    (PaintTarget::Background, self.source.background.as_str())
                } else {
                    let i = self.selected.ok_or("Select a layer first")?;
                    let layer = &self.source.objects[i];
                    if matches!(input, Input::ShiftKey(73)) {
                        let (axis, end) = layer
                            .gradient
                            .as_ref()
                            .map_or((GradientAxis::Horizontal, "#FFFFFF"), |g| {
                                (g.axis, g.end.as_str())
                            });
                        (PaintTarget::End(i, axis), end)
                    } else {
                        (PaintTarget::Fill(i), layer.color.as_str())
                    }
                };
                #[cfg(any(target_os = "linux", target_os = "macos", test))]
                if self.inline_colors {
                    self.color_edit = Some(browser::ColorEdit::new(target, current));
                    return Ok(());
                }
                let initial =
                    u32::from_str_radix(&current[1..], 16).map_err(|_| "Invalid RGB color")?;
                if let Some(rgb) = (self.picker)(initial)? {
                    target.apply(self, &format!("{rgb:06X}"))?;
                    self.message = format!("{}   #{rgb:06X}", target.label());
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
            Input::AlignStage(edge) => {
                let i = self.selected.ok_or("Select a layer first")?;
                // Opposing local transforms may cancel in a composed world matrix.
                let parents = self.source.parent_indices()?;
                if std::iter::successors(Some(i), |&index| parents[index])
                    .any(|index| self.source.objects[index].has_transform())
                {
                    return Err(
                        "Reset layer and ancestor rotation and scale before alignment".into(),
                    );
                }
                let size = self.source.objects[i].size;
                let mut pos = self.engine.world_pos(i).ok_or("Invalid selection")?;
                match edge {
                    Arrow::Left => pos.x = 0,
                    Arrow::Right => pos.x = 900 - size.x,
                    Arrow::Up => pos.y = 0,
                    Arrow::Down => pos.y = 540 - size.y,
                }
                return self.place_selected(pos);
            }
            Input::Key(36) => {
                let i = self.selected.ok_or("Select a layer first")?;
                self.require_flat(i)?;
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
            Input::ShiftKey(key @ (8 | 74 | 76)) => {
                let number = self.active_stop.map_or(self.stop_count()?, |i| i + 1);
                let edit = match key {
                    8 => StopEdit::Remove,
                    74 => StopEdit::Earlier,
                    _ => StopEdit::Later,
                };
                return self.change_stop(number, edit);
            }
            Input::ShiftKey(75) | Input::Key(75) => {
                let count = self.stop_count()?;
                if count > Motion::MAX_WAYPOINTS {
                    return Err("Motion limit reached (16 destinations)".into());
                }
                let index = if matches!(input, Input::ShiftKey(75)) {
                    self.active_stop.unwrap_or(count - 1)
                } else {
                    count
                };
                self.pending_stop = Some(index);
                self.message = if index == count {
                    "Right-drag to add a destination   |   Esc to cancel".into()
                } else {
                    format!(
                        "Right-drag to insert before destination {}   |   Esc to cancel",
                        index + 1
                    )
                };
            }
            Input::ShiftKey(_) => return Ok(()),
            Input::Key(80) if self.selected.is_some() => {
                self.choosing_parent = true;
                self.message = "Click a parent object   |   Esc to cancel".into();
            }
            Input::Key(85) if self.selected.is_some() => return self.reparent(None),
            Input::Down(p) | Input::ShiftDown(p) => {
                self.message.clear();
                if matches!(input, Input::ShiftDown(_)) {
                    if let Some(i) = self.engine.pick_next(p, self.selected) {
                        self.select_layer(i)?;
                    } else {
                        self.selected = None;
                        self.active_stop = None;
                    }
                } else {
                    self.selected = self.engine.pick(p);
                }
                if let Some(i) = self.selected
                    && self.require_flat_parent(i).is_err()
                {
                    self.message =
                        "Layer selected. Reset ancestor rotation and scale before dragging".into();
                    self.drag = None;
                    return Ok(());
                }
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
                    self.require_flat(i)?;
                    self.require_flat_parent(i)?;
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
                        if let Some(index) = self.pending_stop.take() {
                            if !m.weights.is_empty() {
                                m.weights.insert(index, 1);
                            }
                            if index == 0 {
                                m.waypoints
                                    .insert(0, std::mem::replace(&mut m.delta, target));
                            } else {
                                m.waypoints.insert(index - 1, target);
                            }
                            // An append keeps the implicit last-stop selection.
                            self.active_stop = (index < m.waypoints.len()).then_some(index);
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
                    self.message.clear();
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
                if matches!(k, 219 | 221) {
                    let i = selected.ok_or("Select a layer to change opacity")?;
                    let old = self.source.objects[i].opacity;
                    return self.set_opacity(
                        i,
                        if k == 219 {
                            old.saturating_sub(10)
                        } else {
                            (old + 10).min(100)
                        },
                    );
                }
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
                        self.offset_copy(i, &mut copy)?;
                        next.objects.insert(i + 1, copy);
                        selected = Some(i + 1);
                    } else {
                        selected = Some(next.objects.len());
                        next.objects.push(Object {
                            video_frame_ms: None,
                            pcm8: Vec::new(),
                            angle: 0,
                            scale_x_percent: 100,
                            scale_y_percent: 100,
                            opacity: 100,
                            gradient: None,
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
                                    shape_target: None,
                                    rotation_keys: Vec::new(),
                                    opacity_keys: Vec::new(),
                                    delta: Point { x: 0, y: -80 },
                                    period_ms: 2000,
                                    easing: Easing::Smooth,
                                    weights: Vec::new(),
                                    waypoints: Vec::new(),
                                    playing: true,
                                });
                                if self.controller.is_none() && o.on_click.is_none() {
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
    fn game_clock(&self) -> Option<String> {
        let label = self.engine.game_status()?;
        Some(if self.paused {
            format!("{} ms   {label}", self.engine.elapsed_ms())
        } else {
            label
        })
    }
    fn watched_value(&self) -> Option<String> {
        use vetorim_engine::ScriptValue;
        if !self.preview {
            return None;
        }
        if self.input_watch {
            let id = &self.source.objects.get(self.selected?)?.id;
            let state = self.engine.input_state(id)?;
            let why = state
                .blocked_by
                .map_or_else(String::new, |name| format!(" by {name}"));
            return Some(format!(
                "{id} | local={} enabled={}{why} visible={}",
                state.local_enabled,
                state.blocked_by.is_none(),
                state.visible
            ));
        }
        let (name, value) = self.engine.script_fields().nth(self.watch?)?;
        Some(match value {
            ScriptValue::Boolean(v) => format!("{name}:Boolean = {v}"),
            ScriptValue::Text(v) => format!("{name}:String = {v:?}"),
            ScriptValue::Int(v) => format!("{name}:int = {v}"),
        })
    }
    const SELECT_FOR_INPUT: &'static str = "Select a layer in design mode before watching input";

    fn recovery_warning(&self, error: &str) -> String {
        if self.overview.is_some() {
            return "Recovery failed | Esc closes tracks, then S to save".into();
        }
        if let Some(draft) = &self.curve_edit {
            let mut info = draft.readout();
            if !self.message.is_empty() {
                info.push_str(" | ");
                info.push_str(&self.message);
            }
            return format!("Recovery failed | {info} | Enter apply or Esc cancel, then S");
        }
        if self.transforming.is_some() {
            return format!(
                "Recovery failed | {} | Transform: Enter apply or Esc cancel, then S",
                self.message
            );
        }
        if self.grouping.is_some() {
            return format!(
                "Recovery failed | Group: Enter apply, Esc cancel | {}",
                self.message
            );
        }
        if let Some(edit) = &self.vertices {
            if let Some(hint) = edit.removal_hint() {
                return format!("Recovery failed | {hint}, then S | {}", self.message);
            }
            return format!(
                "Recovery failed | Points: Enter apply or Esc cancel, then S | {}",
                self.message
            );
        }
        if self.pen.is_some() {
            let hint = if self.message.is_empty() {
                "Click or drag. Backspace removes."
            } else {
                &self.message
            };
            return format!("Recovery failed | Pen: Enter finish or Esc cancel, then S | {hint}");
        }
        #[cfg(any(target_os = "linux", target_os = "macos", test))]
        if let Some(edit) = &self.color_edit {
            return format!("Recovery failed. {}", edit.hint());
        }

        if self.message.starts_with("Player + web")
            || self.message.starts_with("Web export:")
            || self.message.starts_with("Web export failed:")
            || self.message.starts_with("Project copy")
            || self.message.starts_with("Created project-")
            || self.message.starts_with("Controller creation failed:")
            || self.message.starts_with("Controller edit")
            || self.message == Self::SELECT_FOR_INPUT
            || self.message.starts_with("Frame ")
            || self.message.starts_with("Playback panel")
            || self.message.starts_with("F3 | ")
        {
            let state = if self.preview && self.paused {
                "PAUSED "
            } else {
                ""
            };
            let watch = self
                .watched_value()
                .map_or_else(String::new, |value| format!(" | {value}"));
            return format!(
                "{state}Recovery failed. Press S to save. {}{watch}",
                self.message
            );
        }
        if self.controller.is_some() && self.message.starts_with("Reload failed:") {
            let state = if self.preview && self.paused {
                "PAUSED "
            } else {
                ""
            };
            return format!(
                "VTS | {state}Recovery failed. Press S to save. {}",
                self.message
            );
        }
        if !self.preview {
            if !self.message.is_empty() && self.message == self.game_rules() {
                return format!("Recovery failed. Press S to save. {}", self.message);
            }
            return format!("Recovery failed. Press S to save. {error}");
        }
        let clock = self
            .game_clock()
            .unwrap_or_else(|| format!("{} ms", self.engine.elapsed_ms()));
        let state = if self.paused { "PAUSED " } else { "" };
        let stop = self
            .inspected_stop
            .map_or_else(String::new, |i| format!("Stop {}   ", i + 1));
        if let Some(shown) = self.watched_value() {
            return format!("{state}Recovery failed. Press S to save. | {shown} | {stop}{clock}");
        }
        format!("{state}{stop}{clock}    •    Recovery failed. Press S to save.")
    }
    fn can_switch(&self) -> Result<bool, String> {
        if self.overview.is_some() {
            return Err("Close tracks with Esc".into());
        }
        if self.curve_edit.is_some() {
            return Err("Finish curve editing or press Esc".into());
        }
        if self.transforming.is_some() {
            return Err("Finish transforming or press Esc".into());
        }
        if self.grouping.is_some() {
            return Err("Finish grouping or press Esc".into());
        }
        if self.preview {
            return Ok(false);
        }
        if self.recovered || self.saved != self.source {
            return Err("Save your changes with S before opening another project".into());
        }
        Ok(true)
    }
    fn switch_document(
        &mut self,
        command: Input,
        backup: &mut recovery::Backup,
        choose: impl FnOnce() -> Result<Option<std::path::PathBuf>, String>,
    ) -> Result<bool, String> {
        if !self.can_switch()? {
            return Ok(false);
        }
        #[cfg(windows)]
        if let Input::NewTemplate(name) = command {
            let dir = starter::new_template(name, &self.draft_dir)?;
            let label = dir.file_name().unwrap().to_string_lossy();
            let drawing = dir.join("scene.json");
            let mut open = || -> Result<Self, String> {
                let mut next = Self::new(Scene::read(&drawing)?)?
                    .with_controller(&dir.join("controller.vts"))?;
                next.draft_dir.clone_from(&self.draft_dir);
                next.message = format!("Created {label} • Space to preview • F4 to edit script");
                backup.switch(project_key(&drawing)?)?;
                Ok(next)
            };
            *self = open().map_err(|e| format!("Created {label} but could not open it: {e}"))?;
            return Ok(true);
        }
        #[cfg(windows)]
        if command == Input::OpenProject {
            let Some(path) = choose()? else {
                return Ok(false);
            };
            let hint = "Choose scene.json inside a .vproj folder";
            let dir = path.parent().ok_or(hint)?;
            if path.file_name() != Some(std::ffi::OsStr::new("scene.json")) {
                return Err(hint.into());
            }
            let [drawing, script] = vetorim_format::project_files(dir)?.ok_or(hint)?;
            let mut next = Self::new(Scene::read(&drawing)?)?.with_controller(&script)?;
            next.draft_dir.clone_from(&self.draft_dir);
            backup.switch(project_key(&drawing)?)?;
            *self = next;
            return Ok(true);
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
            {
                return Err("Choose an existing .json source file".into());
            }
            let key = project_key(&path)?;
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            let scene = browser::read_regular(&path)?;
            #[cfg(not(any(target_os = "linux", target_os = "macos")))]
            let scene = {
                if !path.is_file() {
                    return Err("Choose an existing .json source file".into());
                }
                Scene::read(&path)?
            };
            let mut next = Self::new(scene)?;
            #[cfg(any(target_os = "linux", target_os = "macos", test))]
            if path.is_relative() {
                browser::confirm_launch(&self.draft_dir)?;
            }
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
        // Ignore releases and modifiers before transport keys in a Windows batch.
        let transport = || {
            if self.engine.editing_text() {
                return false;
            }
            let first=inputs.iter().find(|i|!matches!(i, Input::Up | Input::Drag(_) | Input::TargetDrag(_) | Input::Key(16..=18 | 160..=165)));
            match first {
                Some(Input::Key(33 | 34) | Input::InspectLabel { .. }) => {
                    let limit = self.source.time_limit_ms.map_or(u64::MAX, u64::from);
                    self.engine.frame_labels().any(|(ms, _)| ms < limit)
                }
                Some(
                    Input::Key(66 | 78 | 82 | 188 | 190)
                    | Input::ShiftKey(188 | 190)
                    | Input::SeekTenth(0..=9)
                    | Input::SeekPermille(0..=1000)
                    | Input::InspectDestination(_),
                ) => true,
                _ => false,
            }
        };
        if self.engine.advance_before_input() && self.preview && !self.paused && !transport() {
            self.engine.advance(ms);
        }
        let mut tick = true;
        let mut export_requested = false;
        for input in inputs {
            if self.preview && self.engine.editing_text() {
                match *input {
                    Input::Key(code) | Input::ShiftKey(code)
                        if !self.paused && self.engine.input_key(code) =>
                    {
                        continue;
                    }
                    Input::Down(_) | Input::Up | Input::Drag(_) => {}
                    _ => continue,
                }
            }
            // Discard queued edits after export, but finish captured gestures.
            if export_requested && !matches!(input, Input::Up) {
                continue;
            }
            #[cfg(any(target_os = "linux", target_os = "macos", test))]
            if let Some(edit) = self.color_edit.take() {
                if edit.consume(self, *input) {
                    break;
                }
                continue;
            }
            if self.overview.is_some()
                || (!self.preview
                    && self.curve_edit.is_none()
                    && self.transforming.is_none()
                    && self.grouping.is_none()
                    && self.pen.is_none()
                    && self.vertices.is_none()
                    && *input == Input::ShiftKey(88))
            {
                if let Err(error) = self.overview_input(*input) {
                    self.message = error;
                }
                if self.overview.is_none() {
                    export_requested = true;
                }
                continue;
            }
            if self.curve_edit.is_some()
                || (self.transforming.is_none()
                    && self.grouping.is_none()
                    && self.pen.is_none()
                    && self.vertices.is_none()
                    && !self.preview
                    && matches!(input, Input::ShiftKey(65 | 82)))
            {
                if let Err(e) = self.curve_input(*input) {
                    self.message = e;
                }
                if self.curve_edit.is_none() {
                    export_requested = true;
                }
                continue;
            }
            if self.transforming.is_some()
                || (self.grouping.is_none()
                    && self.pen.is_none()
                    && self.vertices.is_none()
                    && !self.preview
                    && *input == Input::ShiftKey(70))
            {
                if let Err(e) = self.transform_input(*input) {
                    self.message = e;
                }
                if self.transforming.is_none() {
                    export_requested = true;
                }
                continue;
            }
            if self.grouping.is_some()
                || (self.pen.is_none()
                    && self.vertices.is_none()
                    && !self.preview
                    && matches!(input, Input::ShiftKey(77 | 85)))
            {
                if let Err(e) = self.grouping_input(*input) {
                    self.message = e;
                }
                // Ignore queued commands on exit or failed entry, but finish a captured drag.
                if self.grouping.is_none() {
                    export_requested = true;
                }
                continue;
            }
            if self.vertices.is_some()
                || (self.pen.is_none()
                    && !self.preview
                    && matches!(input, Input::Key(89) | Input::ShiftKey(90)))
            {
                if let Err(message) = self.vertex_input(*input) {
                    self.message = message;
                }
                if self.vertices.is_none() {
                    export_requested = true;
                }
                continue;
            }
            if self.pen.is_some() || (!self.preview && *input == Input::Key(90)) {
                if let Err(message) = self.pen_input(*input) {
                    self.message = message;
                }
                continue;
            }
            #[cfg(windows)]
            if matches!(input, Input::Key(115)) {
                self.message = self
                    .edit_controller_with(|text, note, position, drawing| {
                        let drawing = drawing.clone();
                        vetorim_render::edit_script_checked(
                            text,
                            note,
                            position,
                            Some(Box::new(move |draft| Self::check_draft(&drawing, draft))),
                        )
                    })
                    .unwrap_or_else(|e| format!("Controller edit failed: {e}"));
                export_requested = true;
                continue;
            }
            #[cfg(windows)]
            if matches!(input, Input::AddText | Input::EditText) {
                self.message = self
                    .author_text(*input == Input::AddText, vetorim_render::choose_lettering)
                    .unwrap_or_else(|e| format!("Text: {e}"));
                export_requested = true;
                continue;
            }
            #[cfg(windows)]
            if matches!(input, Input::ImportBmp) {
                self.message = self
                    .import_artwork(vetorim_render::choose_bmp, true)
                    .unwrap_or_else(|e| format!("BMP import failed: {e}"));
                export_requested = true;
                continue;
            }
            #[cfg(windows)]
            if matches!(input, Input::ImportSvg) {
                self.message = self
                    .import_svg(vetorim_render::choose_svg)
                    .unwrap_or_else(|e| format!("SVG import failed: {e}"));
                export_requested = true;
                continue;
            }
            #[cfg(windows)]
            if matches!(input, Input::SaveComponent | Input::InsertComponent) {
                let insert = matches!(input, Input::InsertComponent);
                self.message = self
                    .component_dialog(insert, |ext| {
                        if insert {
                            vetorim_render::choose_component()
                        } else {
                            vetorim_render::choose_output(ext)
                        }
                    })
                    .unwrap_or_else(|e| format!("Component failed: {e}"));
                export_requested = true;
                continue;
            }
            if matches!(input, Input::InsertPanel | Input::BindPanel) {
                self.message = if *input == Input::InsertPanel {
                    self.insert_panel()
                } else {
                    self.bind_panel()
                }
                .unwrap_or_else(|error| format!("Playback panel failed: {error}"));
                export_requested = true;
                continue;
            }
            if matches!(input, Input::Key(119 | 120)) {
                self.message = self
                    .generate_controller(matches!(input, Input::Key(120)))
                    .unwrap_or_else(|e| format!("Controller creation failed: {e}"));
                export_requested = true;
                continue;
            }
            if matches!(input, Input::Key(117 | 118 | 122)) {
                if let Err(error) = self.handle(input) {
                    let action = match input {
                        Input::Key(118) => "Project copy",
                        Input::Key(122) => "Player + web",
                        _ => "Web export",
                    };
                    self.message = format!("{action} failed: {error}");
                }
                export_requested = true;
                continue;
            }
            if matches!(input, Input::Key(116)) && self.controller_path.is_some() {
                if let Err(e) = self.handle(input) {
                    self.message = e;
                }
                tick = false;
                break;
            }
            #[cfg(windows)]
            if matches!(input, Input::AttachController | Input::DetachController) {
                if let Err(error) = self.controller_menu(*input) {
                    self.message = error;
                }
                break;
            }
            #[cfg(windows)]
            if matches!(input, Input::OpenProject | Input::NewTemplate(_)) {
                if self.drag.is_some() || self.drag_start.is_some() {
                    continue;
                }
                if !self.preview {
                    if let Err(error) = switch(self, *input) {
                        self.message = error;
                    }
                    break;
                }
                continue;
            }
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
                self.message = e;
                // Discard input intended for a preview that failed to start.
                if self.controller.is_some()
                    && !self.preview
                    && matches!(input, Input::Key(32) | Input::ShiftKey(66))
                {
                    break;
                }
                #[cfg(any(target_os = "linux", target_os = "macos", test))]
                if self.inline_colors && matches!(input, Input::Key(73 | 79) | Input::ShiftKey(73))
                {
                    break;
                }
            }
        }
        // Editing, undo or redo can change the timing mode in this input batch.
        if self.preview && !self.paused && tick && !self.engine.advance_before_input() {
            self.engine.advance(ms)
        }
        if let Some(view) = &self.overview {
            return view.frame(self);
        }
        if let Some(edit) = &self.curve_edit {
            return edit.frame(self);
        }
        if let Some(edit) = &self.transforming {
            return edit.frame(self);
        }
        if let Some(edit) = &self.vertices {
            return edit.frame(self);
        }
        if let Some(pen) = &self.pen {
            return pen.frame(self);
        }
        let track = self.selected.filter(|_| !self.preview).and_then(|i| {
            self.require_flat(i).ok()?;
            self.require_flat_parent(i).ok()?;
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
            let clock = self.game_clock().unwrap_or_else(|| {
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
                if self.source.time_limit_ms.is_some()
                    || self.source.objects.iter().any(|o| o.motion.is_some())
                {
                    if cfg!(windows) && self.paused {
                        ",/. Seek   Space Edit"
                    } else {
                        "Ctrl+0-9 Seek   Space Edit"
                    }
                } else {
                    "Space Edit"
                }
            } else {
                &self.message
            };
            if let Some(stop) = self.inspected_stop {
                let action = if self.message.is_empty() {
                    "J/L Browse   Space Edit"
                } else {
                    &self.message
                };
                format!("PAUSED   Stop {}   |   {clock}   |   {action}", stop + 1)
            } else if self.message.is_empty() {
                format!("{clock}    •    {controls}{hint}")
            } else {
                let state = if self.paused { "PAUSED " } else { "" };
                format!("{state}{hint}    •    {clock}")
            }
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
        let status = if (self.message.is_empty()
            || self.message.starts_with("Web export:")
            || self.message.starts_with("Player + web:")
            || self.message.starts_with("Project copy:"))
            && let Some(shown) = self.watched_value()
        {
            let hint = if self.input_watch {
                "Shift+Y Off"
            } else {
                "Y Next"
            };
            format!("{shown}  |  {hint}  |  {status}")
        } else {
            status
        };
        let dirty = self.recovered || self.saved != self.source;
        #[cfg(any(target_os = "linux", target_os = "macos", test))]
        let status = self
            .color_edit
            .as_ref()
            .map_or(status, browser::ColorEdit::hint);
        let status = if self.controller.is_some() {
            format!("VTS  |  {status}")
        } else {
            status
        };
        let status = if dirty { format!("* {status}") } else { status };
        Frame {
            dirty,
            active_point: track.and_then(|(origin, m)| {
                if self.pending_stop.is_some() {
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
fn controller_arg(
    path: Option<&std::ffi::OsStr>,
    rest: &[std::ffi::OsString],
) -> Result<Option<std::path::PathBuf>, String> {
    match rest {
        [] if path.is_none_or(|p| p != "--script") => Ok(None),
        [flag, script]
            if flag == "--script"
                && path.is_some_and(|p| p != "--new" && p != "--script")
                && !script.as_encoded_bytes().starts_with(b"--")
                && !script.is_empty() =>
        {
            Ok(Some(script.into()))
        }
        _ => Err(
            "Usage: vetorim-studio [--recover] [--new | name.vproj | scene.json [--script behavior.vts]]".into(),
        ),
    }
}
fn startup(
    mut path: Option<std::ffi::OsString>,
    mut controller: Option<std::path::PathBuf>,
    recover: bool,
) -> Result<(Studio, recovery::Backup), String> {
    if let Some(input) = &path
        && let Some([drawing, script]) = vetorim_format::project_files(input.as_ref())?
    {
        if controller.is_some() {
            return Err("A .vproj project already specifies its controller".into());
        }
        path = Some(drawing.into_os_string());
        controller = Some(script);
    }
    let key = match &path {
        Some(p) if p == "--new" => BLANK_KEY.to_owned(),
        Some(p) => project_key(p.as_ref())?,
        // Stable key for snapshots created before the example was renamed.
        None => "demo:lago".into(),
    };
    let backup = recovery::Backup::new(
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
    if let Some(path) = controller {
        studio = studio.with_controller(&path)?;
    }
    Ok((studio, backup))
}
fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1).peekable();
    #[cfg(target_os = "macos")]
    if args.peek().is_some_and(|arg| arg == "--check-appkit") {
        if args.count() != 1 {
            return Err("Unexpected window check argument".into());
        }
        let mut studio = Studio::new(Scene::parse(DEMO)?)?;
        return vetorim_render::check_appkit(true, |inputs, ms| {
            studio.update_with(inputs, ms, |_, _| Err("Unexpected document command".into()))
        });
    }
    if args.peek().is_some_and(|p| p == "--preview-3d") {
        return preview3d::run(args.skip(1).map(Into::into).collect());
    }
    if args.peek().is_some_and(|p| p == "--import-video") {
        args.next();
        let paths: Vec<std::path::PathBuf> = args.map(Into::into).collect();
        let [source, out, ms, frames @ ..] = paths.as_slice() else {
            return Err("Usage: vetorim-studio --import-video scene.json new.json frame_ms first.bmp second.bmp ...".into());
        };
        return video::import(
            source,
            out,
            ms.to_str()
                .and_then(|s| s.parse().ok())
                .ok_or("Expected milliseconds per frame")?,
            frames,
        );
    }
    if args.peek().is_some_and(|p| p == "--attach-wav") {
        args.next();
        let paths: Vec<std::path::PathBuf> = args.map(Into::into).collect();
        let [drawing, object, wav, out] = paths.as_slice() else {
            return Err(
                "Usage: vetorim-studio --attach-wav drawing.json object sound.wav new.json".into(),
            );
        };
        return sound::attach(
            drawing,
            object.to_str().ok_or("Invalid object ID")?,
            wav,
            out,
        );
    }
    if args
        .peek()
        .is_some_and(|p| p == "--import-svg" || p == "--import-bmp")
    {
        let bmp = args.peek().is_some_and(|p| p == "--import-bmp");
        args.next();
        let paths: Vec<std::path::PathBuf> = args.map(Into::into).collect();
        let [source, svg, out] = paths.as_slice() else {
            return Err(
                "Usage: vetorim-studio (--import-svg | --import-bmp) scene.json artwork new.json"
                    .into(),
            );
        };
        if !out
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        {
            return Err("Choose a new .json drawing".into());
        }
        let mut studio = Studio::new(Scene::read(source)?)?;
        let message = if bmp {
            studio.import_artwork(|| Ok(Some(svg.clone())), true)?
        } else {
            studio.import_svg(|| Ok(Some(svg.clone())))?
        };
        studio.source.save_new(out)?;
        println!("{message} in {}", out.display());
        return Ok(());
    }
    if args.peek().is_some_and(|p| p == "--insert-component") {
        args.next();
        let paths: Vec<std::path::PathBuf> = args.map(Into::into).collect();
        let [source, component, out] = paths.as_slice() else {
            return Err(
                "Usage: vetorim-studio --insert-component scene.json part.vcomp new.json".into(),
            );
        };
        if !out
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        {
            return Err("Choose a new .json drawing".into());
        }
        let mut studio = Studio::new(Scene::read(source)?)?;
        studio.component_dialog(true, |_| Ok(Some(component.clone())))?;
        studio.source.save_new(out)?;
        println!("Created {}", out.display());
        return Ok(());
    }
    if args.peek().is_some_and(|p| p == "--template") {
        args.next();
        let usage = "Usage: vetorim-studio --template <starlock|tidepost> new.vproj";
        let name = args.next().ok_or(usage)?;
        let out = args.next().ok_or(usage)?;
        if args.next().is_some() {
            return Err(usage.into());
        }
        return starter::template(name.to_str().ok_or(usage)?, out.as_ref());
    }
    if args.peek().is_some_and(|p| p == "--project") {
        args.next();
        let paths: Vec<_> = args.collect();
        let [drawing, script, out] = paths.as_slice() else {
            return Err(
                "Usage: vetorim-studio --project scene.json controller.vts new.vproj".into(),
            );
        };
        return starter::project(drawing.as_ref(), script.as_ref(), out.as_ref());
    }
    if args.peek().is_some_and(|p| p == "--starter-controls") {
        args.next();
        let usage = "Usage: vetorim-studio --starter-controls scene.json new.vproj";
        let source = args.next().ok_or(usage)?;
        let out = args.next().ok_or(usage)?;
        if args.next().is_some() {
            return Err(usage.into());
        }
        return starter::controls(source.as_ref(), out.as_ref());
    }
    if args.peek().is_some_and(|p| p == "--starter-group") {
        args.next();
        let usage =
            "Usage: vetorim-studio --starter-group scene.json layer layer [layer ...] new.vproj";
        let source = args.next().ok_or(usage)?;
        let mut rest: Vec<_> = args.collect();
        let out = rest.pop().ok_or(usage)?;
        let layers = rest
            .iter()
            .map(|id| id.to_str().ok_or(usage))
            .collect::<Result<Vec<_>, _>>()?;
        return starter::group(source.as_ref(), &layers, out.as_ref());
    }
    if args.peek().is_some_and(|p| p == "--starter") {
        args.next();
        let usage = "Usage: vetorim-studio --starter scene.json layer new.vproj";
        let source = args.next().ok_or(usage)?;
        let layer = args.next().ok_or(usage)?;
        let out = args.next().ok_or(usage)?;
        if args.next().is_some() {
            return Err(usage.into());
        }
        return starter::run(source.as_ref(), layer.to_str().ok_or(usage)?, out.as_ref());
    }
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
    let controller = controller_arg(path.as_deref(), &args.collect::<Vec<_>>())?;
    let (mut studio, mut backup) = startup(path, controller, recover)?;
    let mut warning = None;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let mut browser = browser::Browser::default();
    #[cfg(windows)]
    let mut audio = vetorim_render::audio::Channel::default();
    vetorim_render::run_with_workspace("Vetorim Studio", menus::STUDIO, |inputs, ms| {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let mut frame = browser.update(&mut studio, &mut backup, inputs, ms);
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let mut frame = studio.update_with(inputs, ms, |s, cmd| {
            s.switch_document(cmd, &mut backup, vetorim_render::choose_source)
        });
        #[cfg(windows)]
        audio.submit(if studio.preview {
            studio.engine.take_sound()
        } else {
            Some(&[])
        });
        let committed_dirty = studio.recovered || studio.saved != studio.source;
        match backup.tick(&studio.source, committed_dirty, ms) {
            Err(e) => warning = Some(e),
            Ok(()) if !committed_dirty || backup.current(&studio.source) => warning = None,
            _ => {}
        }
        if let Some(e) = &warning {
            frame.status = studio.recovery_warning(e);
        }
        (frame, studio.preview_timeline(), menus::workspace(&studio))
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
    pub(super) fn capture_dir() -> std::path::PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "vetorim-capture-{}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        dir
    }
    #[test]
    fn parallel_capture_directories() {
        let threads: Vec<_> = (0..8).map(|_| std::thread::spawn(capture_dir)).collect();
        let dirs: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        for dir in dirs {
            std::fs::remove_dir(dir).unwrap();
        }
    }
    #[test]
    fn workspace_game_and_animation() {
        use std::fs;
        for (name, other) in [("starlock", "tidepost"), ("tidepost", "starlock")] {
            let dir = capture_dir();
            let drawing = dir.join(format!("{name}.json"));
            let script = dir.join(format!("{name}.vts"));
            let scene = fs::read(format!("../../examples/{name}.json")).unwrap();
            let code = fs::read(format!("../../examples/{name}.vts")).unwrap();
            fs::write(&drawing, &scene).unwrap();
            fs::write(&script, &code).unwrap();
            let path = Some(drawing.clone().into_os_string());
            let wrong = format!("../../examples/{other}.vts");
            assert!(startup(path.clone(), Some(wrong.into()), false).is_err());
            let (mut s, _) = startup(path, Some(script.clone()), false).unwrap();
            s.draft_dir.clone_from(&dir);
            let compiled = s.compile_for_playback().unwrap();
            assert!(!s.preview);
            s.update(&[Input::Key(32)], 0);
            assert!(s.preview);
            if name == "starlock" {
                s.update(&[Input::Arrow("up".parse().unwrap())], 0);
                assert_eq!(
                    s.engine.active_position("ship"),
                    Some(Point { x: 63, y: 304 })
                );
            } else {
                assert_eq!(s.engine.visible("sun"), Some(true));
                s.update(&[Input::Down(Point { x: 742, y: 86 }), Input::Up], 0);
                assert_eq!(s.engine.visible("sun"), Some(false));
                assert_eq!(s.engine.visible("moon"), Some(true));
            }
            s.update(&[Input::Key(32)], 0);
            s.update(&[Input::Key(118)], 0);
            let project = dir.join("project-1.vproj");
            let (copy, _) = startup(Some(project.into_os_string()), None, false).unwrap();
            assert!(copy.compile_for_playback().unwrap() == compiled);
            assert_eq!(fs::read(drawing).unwrap(), scene);
            assert_eq!(fs::read(script).unwrap(), code);
            fs::remove_dir_all(dir).unwrap();
        }
    }
    #[test]
    fn grid_formulas_round_trip() {
        use Input::Key;
        use std::fs;
        let dir = capture_dir();
        let original = include_str!("../../../examples/grid-formulas.vts");
        let drawing = include_bytes!("../../../examples/starlock.json");
        let script = dir.join("formulas.vts");
        let source = dir.join("starlock.json");
        fs::write(&script, original).unwrap();
        fs::write(&source, drawing).unwrap();
        let (mut s, _) = startup(
            Some(source.clone().into_os_string()),
            Some(script.clone()),
            false,
        )
        .unwrap();
        s.draft_dir.clone_from(&dir);
        let baseline = s.compile_for_playback().unwrap();
        s.update(&[Key(118)], 0);
        drop(s);
        let open = |number| {
            let path = dir.join(format!("project-{number}.vproj"));
            let (mut studio, _) = startup(Some(path.into_os_string()), None, false).unwrap();
            studio.draft_dir.clone_from(&dir);
            studio
        };
        let mut s = open(1);
        let draft = dir.join("project-1.vproj/controller.vts");
        assert_eq!(fs::read_to_string(&draft).unwrap(), original);
        let scale = |value| original.replace("SCALE:int = 4", &format!("SCALE:int = {value}"));
        fs::write(&draft, scale(i32::MAX)).unwrap();
        let error = s.update(&[Key(116)], 0);
        assert!(error.status.contains("overflow") && !s.preview);
        assert!(s.compile_for_playback().unwrap() == baseline && s.undo.is_empty());
        fs::write(&draft, scale(3)).unwrap();
        s.update(&[Key(116)], 0);
        assert!(s.preview);
        let check_step = |studio: &mut Studio, step| {
            for (direction, dx, dy) in [
                (Arrow::Up, 0, -1),
                (Arrow::Right, 1, -1),
                (Arrow::Left, 0, -1),
                (Arrow::Down, 0, 0),
            ] {
                studio.update(&[Input::Arrow(direction)], 0);
                assert_eq!(
                    studio.engine.active_position("ship"),
                    Some(Point {
                        x: 63 + step * dx,
                        y: 404 + step * dy
                    })
                );
                assert_eq!(
                    studio.engine.active_position("cockpit"),
                    Some(Point {
                        x: 81 + step * dx,
                        y: 384 + step * dy
                    })
                );
            }
        };
        check_step(&mut s, 75);
        s.update(&[Key(32), Key(118)], 0);
        drop(s);
        let mut s = open(2);
        assert_eq!(s.controller.as_deref(), Some(scale(3).as_str()));
        s.update(&[Key(32)], 0);
        check_step(&mut s, 75);
        s.update(&[Key(32), Key(122)], 0);
        drop(s);
        fs::write(&draft, original).unwrap();
        let mut restored = open(1);
        assert!(restored.compile_for_playback().unwrap() == baseline);
        restored.update(&[Key(32)], 0);
        check_step(&mut restored, 100);
        restored.update(&[Key(32), Key(122)], 0);
        let expected = dir.join("expected");
        vetorim_format::web::export_pair(&baseline, &expected).unwrap();
        for file in [
            "project.vplay",
            "Web/index.html",
            "Web/style.css",
            "Web/player.js",
        ] {
            assert_eq!(
                fs::read(dir.join("release-2").join(file)).unwrap(),
                fs::read(expected.join(file)).unwrap()
            );
        }
        assert_ne!(
            fs::read(dir.join("release-1/project.vplay")).unwrap(),
            fs::read(expected.join("project.vplay")).unwrap()
        );
        assert_eq!(
            fs::read_to_string(dir.join("project-2.vproj/controller.vts")).unwrap(),
            scale(3)
        );
        assert_eq!(fs::read_to_string(script).unwrap(), original);
        assert_eq!(fs::read(source).unwrap(), drawing);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn boarding_preview() {
        scripted_flight(
            "boarding",
            include_str!("../../../examples/boarding.replay"),
            14,
        );
    }
    #[test]
    fn movement_limits() {
        let mut s = flight();
        s.controller = Some(include_str!("../../../examples/pilot.vts").replace(
            "envelope.moveBy(40, 0);",
            "envelope.moveBy(10000,-10000); envelope.moveBy(10000,-10000); envelope.moveBy(-5,6);",
        ));
        s.update(&[Input::Key(32), Input::Arrow(Arrow::Right)], 0);
        assert_eq!(
            s.engine.active_position("envelope"),
            Some(Point { x: 10095, y: -9912 })
        );
        assert_eq!(
            s.engine.active_position("badge"),
            Some(Point { x: 10169, y: -9696 })
        );
        s.update(&[Input::Key(82)], 0);
        assert_eq!(
            s.engine.active_position("envelope"),
            Some(Point { x: 100, y: 82 })
        );
    }
    #[test]
    fn docking_preview() {
        scripted_flight(
            "docking",
            include_str!("../../../examples/docking.replay"),
            21,
        );
    }
    #[test]
    fn pilot_preview() {
        scripted_flight("pilot", include_str!("../../../examples/pilot.replay"), 22);
    }
    #[test]
    fn helm_preview() {
        scripted_flight("helm", include_str!("../../../examples/helm.replay"), 24);
    }
    #[test]
    fn frame_precedes_simultaneous_arrow() {
        let mut s = flight()
            .with_controller(std::path::Path::new("../../examples/sun-clock.vts"))
            .unwrap();
        s.update(&[Input::Key(32)], 0);
        s.update(&[], 19);
        s.update(&[Input::Arrow("right".parse().unwrap())], 1);
        assert_eq!(
            s.engine.active_position("sun"),
            Some(Point { x: 674, y: 45 })
        );
        assert_eq!(s.engine.elapsed_ms(), 20);
        s.update(&[], 20);
        assert_eq!(
            s.engine.active_position("sun"),
            Some(Point { x: 674, y: 45 })
        );
        assert_eq!(s.engine.elapsed_ms(), 40);
    }

    #[test]
    fn inspect_string_state() {
        let mut s = flight()
            .with_controller(std::path::Path::new("../../examples/launch-state.vts"))
            .unwrap();
        s.update(&[Input::Key(32)], 0);
        s.update(&[Input::Arrow("right".parse().unwrap())], 0);
        s.watch = s.engine.script_fields().position(|(id, _)| id == "phase");
        assert_eq!(
            s.watched_value().as_deref(),
            Some("phase:String = \"Running\"")
        );
        s.update(&[Input::Key(82)], 0);
        s.watch = s.engine.script_fields().position(|(id, _)| id == "phase");
        assert_eq!(
            s.watched_value().as_deref(),
            Some("phase:String = \"Ready\"")
        );
    }
    #[test]
    fn preview_inherits_alpha() {
        let mut s = flight()
            .with_controller(std::path::Path::new("../../examples/fade.vts"))
            .unwrap();
        s.update(&[Input::Key(32), Input::Key(89)], 0);
        let opacity = |s: &Studio| {
            s.engine
                .frame()
                .into_iter()
                .map(|f| f.alpha)
                .collect::<Vec<_>>()
        };
        assert!(opacity(&s).iter().all(|&a| a == 255));
        s.update(&[Input::Arrow("right".parse().unwrap())], 0);
        let a = opacity(&s);
        assert_eq!(a[0], 128);
        assert_eq!(&a[15..], &[128, 128, 128, 128, 128, 64, 64, 64]);
        s.update(&[Input::Arrow("right".parse().unwrap())], 0);
        assert_eq!(&opacity(&s)[15..], &[0; 8]);
        s.engine.restart();
        assert!(opacity(&s).iter().all(|&a| a == 255));
    }
    #[test]
    fn timed_and_numeric_previews() {
        for (name, replay, count) in [
            ("trail", include_str!("../../../examples/trail.replay"), 28),
            (
                "undo-steps",
                include_str!("../../../examples/undo-steps.replay"),
                27,
            ),
            (
                "acceleration",
                include_str!("../../../examples/acceleration.replay"),
                27,
            ),
            (
                "speed-limit",
                include_str!("../../../examples/speed-limit.replay"),
                22,
            ),
            (
                "shuttle",
                include_str!("../../../examples/shuttle.replay"),
                20,
            ),
            (
                "launch-state",
                include_str!("../../../examples/launch-state.replay"),
                19,
            ),
            (
                "local-steps",
                include_str!("../../../examples/local-steps.replay"),
                20,
            ),
            (
                "scaled-steps",
                include_str!("../../../examples/scaled-steps.replay"),
                19,
            ),
            (
                "path-sum",
                include_str!("../../../examples/path-sum.replay"),
                19,
            ),
            (
                "local-position",
                include_str!("../../../examples/local-position.replay"),
                19,
            ),
            ("fade", include_str!("../../../examples/fade.replay"), 14),
            ("pivot", include_str!("../../../examples/pivot.replay"), 22),
            (
                "twin-drift",
                include_str!("../../../examples/twin-drift.replay"),
                23,
            ),
            (
                "flight-crew",
                include_str!("../../../examples/flight-crew.replay"),
                20,
            ),
            (
                "sun-clock",
                include_str!("../../../examples/sun-clock.replay"),
                51,
            ),
        ] {
            flight_replay(name, replay, count, true);
        }
    }
    fn scripted_flight(name: &str, replay: &str, expected: usize) {
        flight_replay(name, replay, expected, false);
    }
    fn flight_replay(name: &str, replay: &str, expected: usize, select_counter: bool) {
        let scene = if name == "overlays" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/overlays.json")).unwrap())
                .unwrap()
        } else if name == "presets" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/presets.json")).unwrap())
                .unwrap()
        } else if name == "weatherdesk" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/weatherdesk.json")).unwrap())
                .unwrap()
        } else if name == "mixer" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/mixer.json")).unwrap())
                .unwrap()
        } else if name == "manifest" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/manifest.json")).unwrap())
                .unwrap()
        } else if name == "lagoon" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/lagoon.json")).unwrap())
                .unwrap()
        } else if name == "airlock" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/airlock.json")).unwrap())
                .unwrap()
        } else if name == "scanline" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/scanline.json")).unwrap())
                .unwrap()
        } else if name == "switchboard" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/switchboard.json")).unwrap())
                .unwrap()
        } else if name == "outpost" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/outpost.json")).unwrap())
                .unwrap()
        } else if name == "duplex" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/duplex.json")).unwrap())
                .unwrap()
        } else if name == "swell" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/swell.json")).unwrap())
                .unwrap()
        } else if name == "rotor" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/rotor.json")).unwrap())
                .unwrap()
        } else if name == "pulse" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/pulse.json")).unwrap())
                .unwrap()
        } else if name == "marquee" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/marquee.json")).unwrap())
                .unwrap()
        } else if name == "vane" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/vane.json")).unwrap())
                .unwrap()
        } else if name == "lamps" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/lamps.json")).unwrap())
                .unwrap()
        } else if name == "prism" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/prism.json")).unwrap())
                .unwrap()
        } else if name == "glass" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/glass.json")).unwrap())
                .unwrap()
        } else if name == "harbor" {
            Studio::new(Scene::parse(include_bytes!("../../../examples/harbor.json")).unwrap())
                .unwrap()
        } else {
            flight()
        };
        let mut s = scene
            .with_controller(std::path::Path::new(&format!("../../examples/{name}.vts")))
            .unwrap();
        let original = s.source.clone();
        s.update(&[Input::Key(32), Input::Key(89)], 0);
        let mut checks = 0;
        for line in replay.lines() {
            let fields: Vec<_> = line.split_whitespace().collect();
            match fields.as_slice() {
                ["press", key] => {
                    s.update(&[Input::Arrow(key.parse().unwrap())], 0);
                }
                ["space"] => {
                    s.update(&[Input::Key(70)], 0);
                }
                ["visible", id, value] => {
                    assert_eq!(s.engine.visible(id), Some(value.parse().unwrap()), "{line}");
                    checks += 1;
                }
                ["type", text] => {
                    assert!(s.engine.editing_text());
                    for b in text.bytes() {
                        s.update(&[Input::Key(if b == b'_' { 32 } else { b.into() })], 0);
                    }
                }
                [cmd @ ("backspace" | "submit" | "escape")] => {
                    assert!(s.engine.editing_text());
                    s.update(
                        &[Input::Key(match *cmd {
                            "backspace" => 8,
                            "submit" => 13,
                            _ => 27,
                        })],
                        0,
                    );
                }
                ["drag", x, y, u, v] => {
                    s.update(
                        &[
                            Input::Down(Point {
                                x: x.parse().unwrap(),
                                y: y.parse().unwrap(),
                            }),
                            Input::Drag(Point {
                                x: u.parse().unwrap(),
                                y: v.parse().unwrap(),
                            }),
                            Input::Up,
                        ],
                        0,
                    );
                }
                ["click", x, y] => {
                    s.update(
                        &[
                            Input::Down(Point {
                                x: x.parse().unwrap(),
                                y: y.parse().unwrap(),
                            }),
                            Input::Up,
                        ],
                        0,
                    );
                }
                ["advance", ms] => {
                    s.update(&[], ms.parse().unwrap());
                }
                ["restart"] => {
                    if s.engine.editing_text() {
                        s.update(&[Input::Key(27)], 0);
                    }
                    s.update(&[Input::Key(82)], 0);
                }
                ["counter", name, value] => {
                    if select_counter {
                        s.watch = s.engine.script_fields().position(|(id, _)| id == *name);
                    }
                    assert_eq!(
                        s.watched_value(),
                        Some(format!("{name}:int = {value}")),
                        "{line}"
                    );
                    checks += 1;
                }
                ["position", id, x, y] => {
                    assert_eq!(
                        s.engine.active_position(id),
                        Some(Point {
                            x: x.parse().unwrap(),
                            y: y.parse().unwrap()
                        }),
                        "{line}"
                    );
                    checks += 1;
                }
                _ => panic!("{line}"),
            }
        }
        assert_eq!(checks, expected);
        s.update(&[Input::Key(32)], 0);
        assert!(s.source == original && s.saved == original && !s.preview);
    }
    #[test]
    fn duplex_root_and_nested_motion() {
        let mut src = Scene::parse(include_bytes!("../../../examples/duplex.json")).unwrap();
        let script = include_str!("../../../examples/duplex.vts");
        let mut clock = super::stationary_motion();
        clock.playing = false;
        clock.delta.y = 40;
        src.objects
            .iter_mut()
            .find(|o| o.id == "west")
            .unwrap()
            .motion = Some(clock);
        let script = script
            .replace("west:Sprite", "west:MovieClip")
            .replace("west.pauseTree()", "west.pause()");
        let mut engine = crate::Engine::new(Studio::link_scene(&src, &script).unwrap()).unwrap();
        engine.press(crate::Arrow::Left);
        engine.advance(500);
        let pos = |e: &crate::Engine| e.active_position("westFast").unwrap();
        assert_eq!(pos(&engine), Point { x: 230, y: 191 });
        engine.click(Point { x: 205, y: 375 });
        engine.advance(500);
        assert_eq!(pos(&engine), Point { x: 330, y: 191 });
        engine.click(Point { x: 310, y: 375 });
        engine.advance(500);
        assert_eq!(pos(&engine), Point { x: 130, y: 171 });
    }
    #[test]
    fn simultaneous_frame_labels() {
        let mut fields = String::new();
        let mut calls = String::new();
        for (i, id) in [
            "sun", "peak0", "peak1", "peak2", "peak3", "peak4", "ground", "hill0",
        ]
        .iter()
        .enumerate()
        {
            fields += &format!("public var {id}:Sprite; ");
            calls += &format!(r#"{id}.addEventListener(Event.AT_FRAME, run, 1, "L{i:023}"); "#);
        }
        let script = format!(
            "public class Many {{ {fields} public var count:int = 0; public function Many() {{ {calls} }} private function run(event:Event):void {{ count++; }} }}"
        );
        let mut s = flight();
        s.controller = Some(script);
        s.update(&[Input::Key(32)], 0);
        for (key, indices) in [
            (34, vec![0, 1, 2, 3, 4, 5, 6, 7, 0]),
            (33, vec![7, 6, 5, 4, 3, 2, 1, 0]),
        ] {
            for i in indices {
                let f = s.update(&[Input::Key(key)], 0);
                assert!(
                    f.status
                        .chars()
                        .take(75)
                        .collect::<String>()
                        .contains(&format!("PAUSED Frame 1 | L{i:023}"))
                        && f.status.contains("count: 8"),
                    "{}",
                    f.status
                );
                assert_eq!(s.engine.elapsed_ms(), 20);
            }
        }
    }
    #[test]
    fn daybreak_label_navigation() {
        use Input::Key;
        let src = Scene::parse(include_bytes!("../../../examples/flight.json")).unwrap();
        let script = include_str!("../../../examples/daybreak.vts");
        let mut s = Studio::new(src.clone())
            .unwrap()
            .with_controller(std::path::Path::new("../../examples/daybreak.vts"))
            .unwrap();
        let selected = s.selected;
        let menu = Input::InspectLabel { previous: false };
        s.update(&[menu], 0);
        assert!(s.source == src && s.undo.is_empty());
        s.update(&[Key(32)], 0);
        let first = s.update(&[Key(34)], 1200);
        assert!(s.paused && first.status.contains("Frame 50 | Sunrise | 1/3"));
        assert!(s.recovery_warning("denied").contains("Sunrise"));
        assert_eq!(s.engine.elapsed_ms(), 1000);
        assert_eq!(s.engine.active_position("sun").unwrap().x, 575);
        let last = s.update(&[Key(33)], 500);
        assert!(last.status.contains("Dusk") && s.engine.elapsed_ms() == 6200);
        assert_eq!(s.engine.active_position("sun").unwrap().x, 525);
        assert!(s.update(&[menu], 0).status.contains("Sunrise"));
        assert!(!s.update(&[Key(78)], 0).status.contains("Sunrise"));
        assert_eq!(s.engine.elapsed_ms(), 1100);
        s.update(&[Key(82)], 0);
        assert!(!s.paused && s.engine.elapsed_ms() == 0);
        s.update(&[Key(32)], 0);
        assert!(s.source == src && s.selected == selected && s.undo.is_empty());
        for bad in [
            "Record",
            "",
            "2026",
            "two words",
            "a123456789012345678901234",
        ] {
            assert!(
                Studio::link_scene(&src, &script.replace("Sunrise", bad)).is_err(),
                "{bad}"
            );
        }
        let mut plain = Studio::new(src.clone()).unwrap();
        plain.update(&[Key(32)], 0);
        assert!(
            plain
                .update(&[Key(34)], 0)
                .status
                .contains("No reachable frame labels")
        );
        assert!(!plain.paused);
        let mut unnamed = Studio::new(src.clone())
            .unwrap()
            .with_controller(std::path::Path::new("../../examples/sun-clock.vts"))
            .unwrap();
        unnamed.update(&[Key(32)], 0);
        unnamed.update(&[Key(34)], 100);
        assert_eq!(unnamed.engine.elapsed_ms(), 100);
        let mut game = src;
        game.time_limit_ms = Some(6200);
        let text=script.replace("public var sun:Sprite;","public var sun:Sprite; public var peak1:Sprite;").replace("sun.addEventListener","peak1.addEventListener(MouseEvent.CLICK, take); sun.addEventListener").replace("private function rise","private function take(event:MouseEvent):void { peak1.collect(); } private function rise");
        let mut timed =
            Studio::new(Scene::parse(include_bytes!("../../../examples/flight.json")).unwrap())
                .unwrap();
        timed.engine = crate::Engine::new(Studio::link_scene(&game, &text).unwrap()).unwrap();
        timed.source = game;
        timed.preview = true;
        assert!(timed.update(&[Key(33)], 0).status.contains("Record"));
    }
    #[test]
    fn daybreak_frame_cues() {
        flight_replay(
            "daybreak",
            include_str!("../../../examples/daybreak.replay"),
            22,
            true,
        );
        let src = Scene::parse(include_bytes!("../../../examples/flight.json")).unwrap();
        let script = include_str!("../../../examples/daybreak.vts");
        for bad in ["0", "-1", "180001", "1.5", "true"] {
            assert!(
                Studio::link_scene(&src, &script.replace("dip, 300", &format!("dip, {bad}")))
                    .is_err()
            );
        }
        for bad in [
            "Event.AT_FRAME, dip",
            "Event.ENTER_FRAME, dip, 20",
            "Event.AT_FRAME, count, 20",
        ] {
            assert!(
                Studio::link_scene(&src, &script.replace("Event.AT_FRAME, dip, 300", bad)).is_err()
            );
        }
    }
    #[test]
    fn video_input_boundary() {
        let source = Scene::parse(include_bytes!("../../../examples/scanline.json")).unwrap();
        let mut s = Studio::new(source)
            .unwrap()
            .with_controller(std::path::Path::new("../../examples/scanline.vts"))
            .unwrap();
        s.update(&[Input::Key(32)], 0);
        s.update(&[Input::Arrow("right".parse().unwrap())], 200);
        assert_eq!(s.engine.visible("video1Frame1"), Some(true));
        s.update(&[], 199);
        s.update(&[Input::Arrow("left".parse().unwrap())], 1);
        s.update(&[], 200);
        assert_eq!(s.engine.visible("video1Frame2"), Some(true));
    }
    #[test]
    fn video_scanline() {
        flight_replay(
            "scanline",
            include_str!("../../../examples/scanline.replay"),
            19,
            true,
        );
        let source = Scene::parse(include_bytes!("../../../examples/scanline.json")).unwrap();
        let script = include_str!("../../../examples/scanline.vts");
        let compiled = Studio::link_scene(&source, script).unwrap();
        let mut engine = Engine::new(compiled.clone()).unwrap();
        engine.advance(350);
        assert_eq!(engine.visible("video1Frame1"), Some(true));
        engine.press("right".parse().unwrap());
        engine.advance(u64::MAX);
        assert_eq!(engine.visible("video1Frame1"), Some(true));
        engine.advance(185);
        assert_eq!(engine.visible("video1Frame2"), Some(true));
        for (id, kind) in [("hold", "Video"), ("video1", "Sprite")] {
            let bad = script.replace(
                &format!("{id}:{}", if id == "hold" { "Button" } else { "Video" }),
                &format!("{id}:{kind}"),
            );
            assert!(Studio::link_scene(&source, &bad).is_err());
        }
        for ms in [None, Some(19), Some(60001)] {
            let mut bad = compiled.clone();
            bad.objects[6].video_frame_ms = ms;
            assert!(Engine::new(bad).is_err());
        }
        let mut bad = compiled.clone();
        bad.objects[7].shape = Shape::Rect;
        assert!(Engine::new(bad).is_err());
        let mut bad = compiled;
        bad.objects[8].key = Some("up".parse().unwrap());
        assert!(Engine::new(bad).is_err());
    }
    #[test]
    fn audio_airlock() {
        flight_replay(
            "airlock",
            include_str!("../../../examples/airlock.replay"),
            7,
            true,
        );
        let mut src = Scene::parse(include_bytes!("../../../examples/airlock.json")).unwrap();
        let script = include_str!("../../../examples/airlock.vts");
        let mut studio = Studio::new(src.clone())
            .unwrap()
            .with_controller(std::path::Path::new("../../examples/airlock.vts"))
            .unwrap();
        studio.update(&[Input::Key(32)], 0);
        let clip = &src.objects[1].pcm8;
        for _ in 0..2 {
            studio.update(&[Input::Arrow("right".parse().unwrap())], 0);
            assert_eq!(studio.engine.take_sound(), Some(clip.as_slice()));
            assert!(studio.engine.take_sound().is_none());
        }
        studio.update(&[Input::Arrow("left".parse().unwrap())], 0);
        assert_eq!(studio.engine.take_sound(), Some(&[][..]));
        studio.update(&[Input::Arrow("right".parse().unwrap())], 0);
        studio.engine.restart();
        assert_eq!(studio.engine.take_sound(), Some(&[][..]));
        studio.update(&[Input::Arrow("right".parse().unwrap()), Input::Key(32)], 0);
        assert!(!studio.preview);
        assert_eq!(studio.engine.take_sound(), Some(&[][..]));
        assert!(Studio::link_scene(&src, &script.replace("vent:Audio", "vent:Sprite")).is_err());
        assert!(Studio::link_scene(&src, &script.replace("vent.stop()", "cut.stop()")).is_err());
        let mut compiled = Studio::link_scene(&src, script).unwrap();
        compiled.objects[1].pcm8.clear();
        assert!(Engine::new(compiled).is_err());
        src.objects[1].pcm8.clear();
        assert!(Studio::link_scene(&src, script).is_err());
        src.objects[1].pcm8 = vec![128; 8001];
        assert!(Studio::new(src.clone()).is_err());
        for o in &mut src.objects[..4] {
            o.pcm8 = vec![128; 8000];
        }
        assert!(Studio::new(src.clone()).is_ok());
        src.objects[4].pcm8.push(128);
        assert!(Studio::new(src).is_err());
    }
    #[test]
    fn image_lagoon() {
        flight_replay(
            "lagoon",
            include_str!("../../../examples/lagoon.replay"),
            10,
            true,
        );
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/shore.json")).unwrap())
                .unwrap();
        let original = s.source.clone();
        s.import_artwork(|| Ok(Some("../../examples/lagoon.bmp".into())), true)
            .unwrap();
        assert_eq!(s.selected, Some(2));
        let imported = s.source.clone();
        assert!(imported == Scene::parse(include_bytes!("../../../examples/lagoon.json")).unwrap());
        s.restore(false).unwrap();
        assert!(s.source == original);
        s.restore(true).unwrap();
        assert!(s.source == imported);
        let script = include_str!("../../../examples/lagoon.vts");
        let mut bad = imported.clone();
        bad.objects[2].shape = Shape::Rect;
        assert!(Studio::link_scene(&bad, script).is_err());
        bad = imported.clone();
        bad.objects[3].shape = Shape::Ellipse;
        assert!(Studio::link_scene(&bad, script).is_err());
        bad.objects.truncate(3);
        assert!(Studio::link_scene(&bad, script).is_err());
    }
    #[test]
    fn manifest_inputs() {
        flight_replay(
            "manifest",
            include_str!("../../../examples/manifest.replay"),
            15,
            true,
        );
        let src = Scene::parse(include_bytes!("../../../examples/manifest.json")).unwrap();
        let script = include_str!("../../../examples/manifest.vts");
        for bad in [
            script.replace("pilot:TextInput", "pilot:Button"),
            script.replace("pilot.bindText(pilotCaption);", ""),
            script.replace("crew.bindText(crewCaption)", "crew.bindText(pilotCaption)"),
            script.replace("Event.SUBMIT", "MouseEvent.CLICK"),
            script.replace("crew.text", "lock.text"),
            script.replace("submissions++;", "pilotCaption.visible = false;"),
        ] {
            assert!(Studio::link_scene(&src, &bad).is_err(), "{bad}");
        }
        let linked = Studio::link_scene(&src, script).unwrap();
        let mut bytes = vec![];
        linked.write_to(&mut bytes).unwrap();
        assert!(Scene::parse(&bytes).unwrap() == linked);
        let timed = script.replace("public var pilot:TextInput;","public var pilot:TextInput; public var panel:Sprite;")
            .replace("pilot.bindText", "panel.addEventListener(Event.AT_FRAME, disableOnce, 1); pilot.bindText")
            .replace("private function savePilot", "private function disableOnce(e:Event):void {pilot.enabled = false; pilot.enabled = true;} private function savePilot");
        let mut timer = Engine::new(Studio::link_scene(&src, &timed).unwrap()).unwrap();
        timer.click(Point { x: 195, y: 170 });
        assert!(timer.editing_text());
        timer.advance(20);
        assert!(!timer.editing_text());
        let mut engine = Engine::new(linked).unwrap();
        engine.press("left".parse().unwrap());
        engine.click(Point { x: 195, y: 170 });
        assert!(!engine.editing_text());
        engine.click(Point { x: 195, y: 290 });
        assert!(engine.editing_text());
        engine.restart();
        assert!(!engine.editing_text());
    }
    #[test]
    fn mixer_sliders() {
        flight_replay(
            "mixer",
            include_str!("../../../examples/mixer.replay"),
            19,
            true,
        );
        let mut src = Scene::parse(include_bytes!("../../../examples/mixer.json")).unwrap();
        let script = include_str!("../../../examples/mixer.vts");
        for bad in [
            script.replace("speed:Slider", "speed:Button"),
            script.replace("speed.bindThumb(speedKnob);", ""),
            script.replace("light.bindThumb(lightKnob)", "light.bindThumb(speedKnob)"),
            script.replace("speed.value = 25", "speed.value = 101"),
            script.replace("speed.value = 25", "speedKnob.x = 2"),
            script.replace("light.value", "lock.value"),
        ] {
            assert!(Studio::link_scene(&src, &bad).is_err(), "{bad}");
        }
        let linked = Studio::link_scene(&src, script).unwrap();
        let mut bytes = vec![];
        linked.write_to(&mut bytes).unwrap();
        assert!(Scene::parse(&bytes).unwrap() == linked);
        let mut held = Engine::new(linked.clone()).unwrap();
        held.click(Point { x: 450, y: 170 });
        held.press("left".parse().unwrap());
        held.drag_slider(Point { x: 500, y: 170 });
        held.press("left".parse().unwrap());
        held.drag_slider(Point { x: 700, y: 170 });
        assert_eq!(
            held.active_position("speedKnob"),
            Some(Point { x: 430, y: 150 })
        );
        let track = src.objects.iter_mut().find(|o| o.id == "speed").unwrap();
        track.scale_x_percent = 50;
        let mut engine = Engine::new(Studio::link_scene(&src, script).unwrap()).unwrap();
        engine.click(Point { x: 315, y: 170 });
        assert_eq!(
            engine.active_position("speedKnob"),
            Some(Point { x: 305, y: 150 })
        );
        engine.release_slider();
        engine.drag_slider(Point { x: 800, y: 170 });
        assert_eq!(
            engine.active_position("speedKnob"),
            Some(Point { x: 305, y: 150 })
        );
        src.objects
            .iter_mut()
            .find(|o| o.id == "speedKnob")
            .unwrap()
            .pos
            .x = 1;
        assert!(Studio::link_scene(&src, script).is_err());
    }
    #[test]
    fn weatherdesk_combos() {
        flight_replay(
            "weatherdesk",
            include_str!("../../../examples/weatherdesk.replay"),
            21,
            true,
        );
        let src = Scene::parse(include_bytes!("../../../examples/weatherdesk.json")).unwrap();
        let script = include_str!("../../../examples/weatherdesk.vts");
        for bad in [
            script.replace("theme:ComboBox", "theme:Button"),
            script.replace("theme.bindList(themeList, themeValue);", ""),
            script.replace("windList, windValue", "themeList, windValue"),
            script.replace("windList, windValue", "windList, themeValue"),
            script.replace("theme.choose", "sunRow.choose"),
            script.replace("theme.expanded", "sunRow.expanded"),
            script.replace("ICE", "ice"),
        ] {
            assert!(Studio::link_scene(&src, &bad).is_err(), "{bad}");
        }
        let linked = Studio::link_scene(&src, script).unwrap();
        let mut bytes = vec![];
        linked.write_to(&mut bytes).unwrap();
        assert!(Scene::parse(&bytes).unwrap() == linked);
        for id in ["missing", "themeValue", "themeList"] {
            let mut invalid = linked.clone();
            invalid.combo_lists.push(id.into());
            assert!(invalid.validate().is_err());
        }
        let mut reordered = src.clone();
        let index = |id: &str| src.objects.iter().position(|o| o.id == id).unwrap();
        reordered.objects.swap(index("theme"), index("themeValue"));
        assert!(Studio::link_scene(&reordered, script).is_err());
        let mut broken = src;
        broken
            .objects
            .iter_mut()
            .find(|o| o.id == "iceRow")
            .unwrap()
            .parent = Some("windList".into());
        assert!(Studio::link_scene(&broken, script).is_err());
    }
    #[test]
    fn preset_radios() {
        flight_replay(
            "presets",
            include_str!("../../../examples/presets.replay"),
            22,
            true,
        );
        let src = Scene::parse(include_bytes!("../../../examples/presets.json")).unwrap();
        let script = include_str!("../../../examples/presets.vts");
        for bad in [
            script.replace("fast:RadioButton", "fast:CheckBox"),
            script.replace("fastDot, slow", "fastDot, fast"),
            script.replace("slowDot, slow", "slowDot, fast"),
            script.replace("nightDot, day", "dayDot, day"),
            script.replace("changes++;", "fastDot.visible = true;"),
            script.replace(".selected", ".checked"),
            script.replace("event.currentTarget.select()", "lock.select()"),
        ] {
            assert!(Studio::link_scene(&src, &bad).is_err(), "{bad}");
        }
        let linked = Studio::link_scene(&src, script).unwrap();
        let mut bytes = vec![];
        linked.write_to(&mut bytes).unwrap();
        assert!(Scene::parse(&bytes).unwrap() == linked);
        for bad in [
            vec![],
            vec![vec!["slowDot".into()]],
            vec![vec!["slowDot".into(), "slowDot".into()]],
            vec![vec!["slowDot".into(), "missing".into()]],
        ] {
            let mut invalid = linked.clone();
            invalid.radio_groups = bad;
            assert!(invalid.validate().is_err());
        }
    }
    #[test]
    fn overlay_checkboxes() {
        flight_replay(
            "overlays",
            include_str!("../../../examples/overlays.replay"),
            20,
            true,
        );
        let mut src = Scene::parse(include_bytes!("../../../examples/overlays.json")).unwrap();
        let script = include_str!("../../../examples/overlays.vts");
        for bad in [
            script.replace("grid:CheckBox", "grid:Button"),
            script.replace("grid.bindMark(gridTick);", ""),
            script.replace("guides.bindMark(guidesTick)", "guides.bindMark(gridTick)"),
            script.replace(
                "grid.bindMark(gridTick);",
                "grid.bindMark(gridTick); grid.bindMark(gridTick);",
            ),
            script.replace("if (event.currentTarget.checked)", "if (lock.checked)"),
            script.replace("checked = false", "checked = 1"),
            script.replace("!event.currentTarget.checked", "!grid.checked"),
        ] {
            assert!(Studio::link_scene(&src, &bad).is_err(), "{bad}");
        }
        let tick = src.objects.iter_mut().find(|o| o.id == "gridTick").unwrap();
        tick.parent = Some("guides".into());
        assert!(Studio::link_scene(&src, script).is_err());
    }
    #[test]
    fn switchboard_labels() {
        flight_replay(
            "switchboard",
            include_str!("../../../examples/switchboard.replay"),
            9,
            true,
        );
        let src = Scene::parse(include_bytes!("../../../examples/switchboard.json")).unwrap();
        let script = include_str!("../../../examples/switchboard.vts");
        for bad in [
            script.replace("power:Label", "power:Sprite"),
            script.replace("panel:Sprite", "panel:Label"),
            script.replace(r#""ON""#, r#""on""#),
            script.replace(r#""ON""#, r#"" ""#),
            script.replace("power.text =", "power.text +="),
        ] {
            assert!(Studio::link_scene(&src, &bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn outpost_scenes() {
        flight_replay(
            "outpost",
            include_str!("../../../examples/outpost.replay"),
            26,
            true,
        );
        let mut src = Scene::parse(include_bytes!("../../../examples/outpost.json")).unwrap();
        let script = include_str!("../../../examples/outpost.vts");
        let linked = Studio::link_scene(&src, script).unwrap();
        assert_eq!(linked.scene_groups, ["dunes", "fjord"]);
        let mut bytes = Vec::new();
        linked.write_to(&mut bytes).unwrap();
        assert!(Scene::parse(&bytes).unwrap() == linked);
        for bad in [
            script.replace("dunes:SceneGroup", "dunes:Sprite"),
            script.replace("coast:Sprite", "coast:SceneGroup"),
            script.replace("fjord.activate()", "fjord.activate(1)"),
        ] {
            assert!(Studio::link_scene(&src, &bad).is_err());
        }
        for names in [
            vec!["dunes", "dunes"],
            vec!["missing"],
            vec!["dunesOrbit"],
            vec!["bar"],
        ] {
            src.scene_groups = names.into_iter().map(String::from).collect();
            assert!(src.validate().is_err());
        }
        src.scene_groups.clone_from(&linked.scene_groups);
        assert!(src.validate().is_ok());
        assert!(Studio::link_scene(&src, script).is_err());
        assert!(Studio::new(src).is_err());
        let mut invalid = linked;
        invalid.scene_groups.pop();
        assert!(invalid.validate().is_err());
    }
    #[test]
    fn duplex_symbol_playback() {
        flight_replay(
            "duplex",
            include_str!("../../../examples/duplex.replay"),
            21,
            false,
        );
        let src = Scene::parse(include_bytes!("../../../examples/duplex.json")).unwrap();
        let script = include_str!("../../../examples/duplex.vts");
        for bad in [
            "westPlay.playTree()",
            "unknown.playTree()",
            "west.playTree(1)",
            "west.play()",
        ] {
            assert!(
                Studio::link_scene(&src, &script.replace("west.playTree()", bad)).is_err(),
                "{bad}"
            );
        }
    }
    #[test]
    fn gradient_recipe_export() {
        let source = Scene::parse(include_bytes!("../../../examples/glass.json")).unwrap();
        for invalid in [
            "vertical 00FF",
            "vertical GGFF11",
            "diagonal 112233",
            "off 443322",
        ] {
            assert!(
                recipe::apply(
                    source.clone(),
                    &format!("select-id pane\ngradient {invalid}")
                )
                .is_err()
            );
        }
        let mut s = recipe::apply(
            source.clone(),
            "select-id pane\ngradient vertical 1122aa\nfill 0088FF",
        )
        .unwrap()
        .with_controller(std::path::Path::new("../../examples/glass.vts"))
        .unwrap();
        let dir = capture_dir();
        let json = dir.join("paint.json");
        let player = dir.join("paint.vplay");
        s.save_to(&json, false).unwrap();
        s.save_to(&player, true).unwrap();
        assert!(Scene::read(json).unwrap() == s.source);
        let compiled = Scene::read(player).unwrap();
        assert!(compiled.objects[0].code.is_some());
        let frame = Engine::new(compiled).unwrap().frame();
        assert_eq!(frame[0].gradient.unwrap().end, 0x1122aa);
        assert_eq!(frame[0].rgb, 0x0088ff);
        assert_eq!(frame[0].alpha, 153);
        assert_eq!(frame[1].alpha, 77);
        let flat = recipe::apply(s.source, "select-id pane\ngradient off").unwrap();
        assert!(flat.source.objects[0].gradient.is_none());
        assert_eq!(flat.source.objects[0].color, "#0088FF");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn rotor_svg() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/rotor.json")).unwrap())
                .unwrap();
        s.update(&[Input::Key(32)], 0);
        s.update(&[], 500);
        s.update(&[Input::Key(70)], 0);
        let dir = capture_dir();
        let path = dir.join("rotor.svg");
        s.capture_svg(|_| Ok(Some(path.clone()))).unwrap();
        let svg = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
        assert!(
            svg.replace(" -0 ", " 0 ")
                .contains("matrix(0 -1 1 0 410 200)"),
            "{svg}"
        );
        assert!(svg.contains("fill-opacity=\"0.8\""));
    }
    #[test]
    fn shape_tween_svg() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/swell.json")).unwrap())
                .unwrap();
        s.update(&[Input::Key(32)], 0);
        s.update(&[], 1000);
        s.update(&[Input::Key(70)], 0);
        let dir = capture_dir();
        let path = dir.join("swell.svg");
        s.capture_svg(|_| Ok(Some(path.clone()))).unwrap();
        let svg = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
        assert!(
            svg.contains("200.000,216.000") && svg.contains("matrix(1.5 0 -0 1.5 150 90)"),
            "{svg}"
        );
    }
    #[test]
    fn swell_preview() {
        flight_replay(
            "swell",
            include_str!("../../../examples/swell.replay"),
            12,
            true,
        );
    }
    #[test]
    fn rotor_preview() {
        flight_replay(
            "rotor",
            include_str!("../../../examples/rotor.replay"),
            20,
            true,
        );
    }
    #[test]
    fn pulse_preview() {
        flight_replay(
            "pulse",
            include_str!("../../../examples/pulse.replay"),
            11,
            true,
        );
    }
    #[test]
    fn marquee_preview() {
        flight_replay(
            "marquee",
            include_str!("../../../examples/marquee.replay"),
            11,
            true,
        );
    }
    #[test]
    fn vane_preview() {
        flight_replay(
            "vane",
            include_str!("../../../examples/vane.replay"),
            13,
            true,
        );
    }
    #[test]
    fn lamps_preview() {
        flight_replay(
            "lamps",
            include_str!("../../../examples/lamps.replay"),
            18,
            true,
        );
    }

    #[test]
    fn prism_preview() {
        flight_replay(
            "prism",
            include_str!("../../../examples/prism.replay"),
            6,
            true,
        );
    }

    #[test]
    fn glass_preview() {
        flight_replay(
            "glass",
            include_str!("../../../examples/glass.replay"),
            9,
            true,
        );
    }

    #[test]
    fn opacity_history_and_limits() {
        let source = Scene::parse(include_bytes!("../../../examples/glass.json")).unwrap();
        for bad in ["-1", "+5", "101", "0.5", "256"] {
            assert!(
                recipe::apply(source.clone(), &format!("select-id pane\nopacity {bad}")).is_err()
            );
        }
        let mut s = recipe::apply(source, "select-id pane\nopacity 37").unwrap();
        assert_eq!(s.source.objects[0].opacity, 37);
        s.handle(&Input::Key(219)).unwrap();
        assert_eq!(s.source.objects[0].opacity, 27);
        s.restore(false).unwrap();
        assert_eq!(s.source.objects[0].opacity, 37);
        s.restore(true).unwrap();
        assert_eq!(s.source.objects[0].opacity, 27);
        for (key, end) in [(219, 0), (221, 100)] {
            for _ in 0..12 {
                s.handle(&Input::Key(key)).unwrap();
            }
            assert_eq!(s.source.objects[0].opacity, end);
            assert_eq!(s.source.objects[1].opacity, 50);
        }
        s.handle(&Input::Key(32)).unwrap();
        s.handle(&Input::Key(219)).unwrap();
        assert_eq!(s.source.objects[0].opacity, 100);
    }

    #[test]
    fn harbor_path_preview() {
        flight_replay(
            "harbor",
            include_str!("../../../examples/harbor.replay"),
            9,
            true,
        );
    }
    #[test]
    fn comparison_preview() {
        let tickets = include_str!("../../../examples/tickets.vts");
        for (start, condition, expected) in [
            (
                i32::MAX,
                "tickets > 2147483647 || tickets !== 2147483647",
                i32::MAX,
            ),
            (
                i32::MIN,
                "tickets < -2147483648 || tickets <= -2147483648",
                0,
            ),
            (-1, "tickets != -1 || tickets === -1 && tickets > -2", 0),
            (1, "tickets < 0 || tickets <= 0 && tickets !== 0", 1),
        ] {
            let mut s = flight();
            s.controller = Some(
                tickets
                    .replace("int = 0", &format!("int = {start}"))
                    .replace("tickets >= 2 && !envelope.playing", condition),
            );
            s.update(
                &[
                    Input::Key(32),
                    Input::Key(89),
                    Input::Down(Point { x: 185, y: 173 }),
                    Input::Up,
                ],
                0,
            );
            assert_eq!(
                s.watched_value(),
                Some(format!("tickets:int = {expected}")),
                "{condition}"
            );
        }
    }

    #[test]
    fn portable_project_startup() {
        let root = capture_dir();
        let project = root.join("My harbor.vproj");
        std::fs::create_dir(&project).unwrap();
        let draw = project.join("scene.json");
        let script = project.join("controller.vts");
        let open = || startup(Some(project.clone().into_os_string()), None, false);
        std::fs::write(&draw, include_bytes!("../../../examples/tidepost.json")).unwrap();
        assert!(open().is_err());
        std::fs::write(&script, include_bytes!("../../../examples/flight.vts")).unwrap();
        assert!(open().is_err());
        std::fs::write(&script, include_bytes!("../../../examples/tidepost.vts")).unwrap();
        assert!(
            startup(
                Some(project.clone().into_os_string()),
                Some(script.clone()),
                false
            )
            .is_err()
        );
        let (s, _) = open().unwrap();
        let (explicit, _) = startup(Some(draw.into_os_string()), Some(script), false).unwrap();
        assert!(s.controller_path == explicit.controller_path && s.controller.is_some());
        assert!(s.compile_for_playback().unwrap() == explicit.compile_for_playback().unwrap());
        std::fs::remove_dir_all(root).unwrap();
    }
    fn flight() -> Studio {
        Studio::new(Scene::parse(include_bytes!("../../../examples/flight.json")).unwrap()).unwrap()
    }
    #[cfg(windows)]
    #[test]
    fn controller_menu_transaction() {
        use Input::{AttachController as Attach, DetachController as Detach, Key};
        fn pick(name: &str) -> std::path::PathBuf {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples")
                .join(name)
        }
        let mut s = flight();
        s.selected = Some(0);
        s.update(&[Key(67)], 0);
        let plain = s.compile_for_playback().unwrap();
        let before = (s.source.clone(), s.saved.clone(), s.undo.clone());
        s.controller_picker = || Ok(Some(pick("flight.vts")));
        s.recovered = true;
        let frame = s.update(&[Attach, Key(46)], 0);
        assert!(frame.dirty && frame.status.contains("VTS") && !s.preview);
        let linked = s.compile_for_playback().unwrap();
        assert!(linked != plain);
        let old_path = s.controller_path.clone();
        for i in 0..5 {
            s.controller_picker = match i {
                0 => || Ok(None),
                1 => || Err("dialog".into()),
                2 => || Ok(Some(pick("flight.json"))),
                3 => || Ok(Some(pick("missing.vts"))),
                _ => || Ok(Some(pick("sunvault.vts"))),
            };
            s.update(&[Attach, Input::Undo], 0);
            assert_eq!(s.controller_path, old_path);
            assert!(s.compile_for_playback().unwrap() == linked);
        }
        s.controller_picker = || Ok(Some(pick("clearance.vts")));
        s.update(&[Attach, Key(32)], 0);
        assert!(!s.preview && s.controller_path != old_path);
        let replacement = s.compile_for_playback().unwrap();
        assert!(replacement != linked && replacement != plain);
        s.update(&[Key(116)], 0);
        assert!(s.preview && s.compile_for_playback().unwrap() == replacement);
        s.controller_picker = || panic!("unexpected picker");
        s.update(&[Attach], 0);
        s.update(&[Detach], 0);
        assert!(s.controller.is_some());
        s.update(&[Key(32)], 0);
        s.choosing_parent = true;
        s.update(&[Attach], 0);
        s.choosing_parent = false;
        let frame = s.update(&[Detach, Key(46)], 0);
        assert!(frame.dirty && !frame.status.contains("VTS"));
        assert!(s.controller_path.is_none() && s.compile_for_playback().unwrap() == plain);
        assert!(s.recovered && (s.source, s.saved, s.undo) == before);
    }

    #[test]
    fn reload_controller_transaction() {
        let dir = capture_dir();
        let script = dir.join("Flight controller.vts");
        let old = include_bytes!("../../../examples/flight.vts");
        let replacement = include_bytes!("../../../examples/clearance.vts");
        std::fs::write(&script, old).unwrap();
        let mut s = flight().with_controller(&script).unwrap();
        s.selected = Some(0);
        s.handle(&Input::Key(67)).unwrap();
        let original = s.source.clone();
        let saved = s.saved.clone();
        let history = s.undo.clone();
        let snapshot = s.compile_for_playback().unwrap();
        let f5 = Input::Key(116);
        let panel = Input::Down(Point { x: 185, y: 173 });
        let sun = Input::Down(Point { x: 740, y: 110 });
        let key = Input::Key;
        std::fs::write(&script, b"invalid script").unwrap();
        let f = s.update(&[f5, key(46), Input::Undo], 500);
        assert!(f.dirty && f.status.contains("Reload failed") && !s.preview);
        let warning = s.recovery_warning("access denied");
        for expected in ["VTS", "Recovery failed", "Press S", "Reload failed: 1:1"] {
            assert!(warning.contains(expected), "{warning}");
        }
        assert!(
            s.undo == history && s.source == original && s.saved == saved && s.selected == Some(0)
        );
        s.inline_colors = true;
        for code in [73, 79] {
            s.update(&[key(code)], 0);
            let modal = s.recovery_warning("access denied");
            assert!(
                modal.contains("Esc cancel") && !modal.contains("Press S"),
                "{modal}"
            );
            s.update(&[key(27)], 0);
            assert_eq!(s.recovery_warning("access denied"), warning);
        }
        s.update(&[key(32), panel, Input::Up], 800);
        assert_eq!(
            s.engine.active_position("badge"),
            Some(Point { x: 174, y: 304 })
        );
        assert!(s.compile_for_playback().unwrap() == snapshot);
        std::fs::write(&script, replacement).unwrap();
        s.update(&[f5, key(32), sun, Input::Up], 4000);
        assert!(s.preview && !s.paused && s.engine.elapsed_ms() == 0);
        assert!(s.compile_for_playback().unwrap() != snapshot);
        s.update(&[panel, Input::Up], 800);
        assert_eq!(
            s.engine.active_position("badge"),
            Some(Point { x: 174, y: 298 })
        );
        s.update(&[sun, Input::Up, key(70)], 0);
        assert!(s.paused);
        let accepted = s.compile_for_playback().unwrap();
        let broken = std::str::from_utf8(replacement)
            .unwrap()
            .replace("basket", "unknown");
        for bad in [broken.as_bytes(), &[255u8], &vec![b' '; 65537], &[]] {
            std::fs::write(&script, bad).unwrap();
            let result = s.update(&[f5, key(82), key(32)], 5000);
            assert!(result.status.contains("Reload failed"), "{}", result.status);
            let warning = s.recovery_warning("access denied");
            for expected in [
                "VTS",
                "PAUSED",
                "Recovery failed",
                "Press S",
                "Reload failed:",
                s.message.as_str(),
            ] {
                assert!(warning.contains(expected), "{warning}");
            }
            assert!(s.engine.elapsed_ms() == 800 && s.preview && s.paused);
            assert!(s.compile_for_playback().unwrap() == accepted);
        }
        std::fs::remove_file(&script).unwrap();
        assert!(
            s.update(&[f5, key(32)], 10)
                .status
                .contains("Reload failed")
        );
        s.update(&[key(70), panel, Input::Up], 0);
        s.update(&[], 4100);
        assert_eq!(
            s.engine.active_position("envelope"),
            Some(Point { x: 564, y: 142 })
        );
        let out = dir.join("last-good.vplay");
        s.save_to(&out, true).unwrap();
        assert!(Scene::read(&out).unwrap() == accepted);
        s.update(&[key(32)], 0);
        assert!(
            s.undo == history && s.source == original && s.saved == saved && s.selected == Some(0)
        );
        std::fs::write(&script, old).unwrap();
        s.update(&[f5, Input::Undo], 500);
        assert!(
            s.preview
                && s.engine.elapsed_ms() == 0
                && s.compile_for_playback().unwrap() == snapshot
        );
        assert_eq!(std::fs::read(&script).unwrap(), old);
        std::fs::remove_file(out).unwrap();
        std::fs::remove_file(script).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn compound_preview_precedence() {
        let original = include_str!("../../../examples/safety.vts");
        let grouped = original.replace(
            "overrideOnce || !envelope.playing",
            "(overrideOnce || !envelope.playing)",
        );
        for (script, expected) in [(original, 564), (grouped.as_str(), 100)] {
            let mut s = flight();
            s.controller = Some(script.into());
            s.update(
                &[
                    Input::Key(32),
                    Input::Down(Point { x: 740, y: 110 }),
                    Input::Up,
                    Input::Down(Point { x: 185, y: 173 }),
                    Input::Up,
                ],
                4100,
            );
            assert_eq!(s.engine.active_position("envelope").unwrap().x, expected);
        }
    }
    #[test]
    fn web_export_finishes_drag() {
        let start = Point { x: 740, y: 110 };
        let end = Point { x: 450, y: 180 };
        for right in [false, true] {
            for invalid in [false, true] {
                let mut s = flight();
                let root = capture_dir();
                s.draft_dir.clone_from(&root);
                let original = s.source.clone();
                let index = s
                    .source
                    .objects
                    .iter()
                    .position(|o| o.id == "envelope")
                    .unwrap();
                s.selected = Some(index);
                if invalid {
                    s.controller = Some("bad".into());
                }
                let (begin, movement) = if right {
                    (Input::Target(start), Input::TargetDrag(end))
                } else {
                    (Input::Down(start), Input::Drag(end))
                };
                let frame = s.update(
                    &[
                        begin,
                        movement,
                        Input::Key(117),
                        Input::Key(46),
                        Input::Up,
                        Input::Undo,
                    ],
                    0,
                );
                assert!(
                    frame.dirty
                        && frame.status.contains(if invalid {
                            "Web export failed"
                        } else {
                            "web-1"
                        })
                );
                assert!(s.drag.is_none() && s.drag_start.is_none() && !s.targeting);
                assert!(s.undo.len() == 1 && s.source.objects.len() == original.objects.len());
                #[cfg(windows)]
                {
                    s.controller_picker = || Ok(Some("../../examples/tickets.vts".into()));
                    s.update(&[Input::AttachController], 0);
                    assert!(s.controller_path.is_some());
                }
                s.update(&[Input::Undo], 0);
                assert!(s.source == original);
                if !invalid {
                    let out = root.join("web-1");
                    for file in ["index.html", "style.css", "player.js"] {
                        std::fs::remove_file(out.join(file)).unwrap();
                    }
                    std::fs::remove_dir(out).unwrap();
                }
                std::fs::remove_dir(root).unwrap();
            }
        }
    }
    #[test]
    #[cfg(windows)]
    fn native_script_correction() {
        use Input::Key;
        use std::fs;
        for name in ["starlock", "tidepost"] {
            let root = capture_dir();
            let project = root.join("Original.vproj");
            starter::template(name, &project).unwrap();
            let drawing = project.join("scene.json");
            let script = project.join("controller.vts");
            let original = fs::read(&drawing).unwrap();
            let code = fs::read_to_string(&script).unwrap();
            let (mut studio, _) = startup(Some(project.into_os_string()), None, false).unwrap();
            studio.draft_dir.clone_from(&root);
            let before = studio.compile_for_playback().unwrap();
            let (draft, location, token) = if name == "starlock" {
                (
                    code.replace("Keyboard.UP);", "Keyboard.TEMP)")
                        .replace("Keyboard.DOWN", "Keyboard.UP")
                        .replace("Keyboard.TEMP", "Keyboard.DOWN"),
                    "16:9:",
                    "south.addEventListener",
                )
            } else {
                (
                    code.replace("light.visible = true;", "light.visible = false"),
                    "19:5:",
                    "}\n\n    private function dawn",
                )
            };
            let corrected = draft
                .replace("\r\n", "\n")
                .replacen(token, &format!(";{token}"), 1);
            let copy = root.join("project-1.vproj");
            for save in [false, true] {
                let feedback = vetorim_render::exercise_draft(&draft, save, || {
                    studio.update(&[Key(115)], 0);
                });
                assert_eq!(feedback.len(), 3, "{name}: {feedback:?}");
                assert_eq!(feedback[0], format!("{location} expected ';'"));
                assert!(feedback[1].starts_with("Draft changed."), "{feedback:?}");
                assert!(
                    feedback[2].contains("Script valid for this scene"),
                    "{feedback:?}"
                );
                assert_eq!(fs::read(&drawing).unwrap(), original);
                assert_eq!(fs::read_to_string(&script).unwrap(), code);
                if !save {
                    assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
                    assert_eq!(studio.controller_path.as_ref(), Some(&script));
                    assert!(studio.compile_for_playback().unwrap() == before);
                }
            }
            assert_eq!(studio.controller_path, Some(copy.join("controller.vts")));
            assert_eq!(
                fs::read_to_string(copy.join("controller.vts")).unwrap(),
                corrected
            );
            assert_eq!(fs::read(copy.join("scene.json")).unwrap(), original);
            let (reopened, _) = startup(Some(copy.into_os_string()), None, false).unwrap();
            let compiled = reopened.compile_for_playback().unwrap();
            assert!(compiled != before && compiled == studio.compile_for_playback().unwrap());
            studio.update(&[Key(32)], 0);
            assert!(studio.preview);
            if name == "starlock" {
                studio.update(&[Input::Arrow("down".parse().unwrap())], 0);
                assert_eq!(
                    studio.engine.active_position("ship"),
                    Some(Point { x: 63, y: 304 })
                );
            } else {
                assert_eq!(studio.engine.visible("light"), Some(true));
                studio.update(&[Input::Down(Point { x: 742, y: 86 }), Input::Up], 0);
                assert_eq!(studio.engine.visible("light"), Some(false));
            }
            studio.update(&[Key(122)], 0);
            let expected = root.join("expected");
            vetorim_format::web::export_pair(&compiled, &expected).unwrap();
            for file in [
                "project.vplay",
                "Web/index.html",
                "Web/style.css",
                "Web/player.js",
            ] {
                assert_eq!(
                    fs::read(root.join("release-1").join(file)).unwrap(),
                    fs::read(expected.join(file)).unwrap()
                );
            }
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    #[cfg(windows)]
    fn native_template_workflow() {
        use Input::Key;
        use std::fs;
        use vetorim_render::dispatch_file_item;
        assert!(
            dispatch_file_item(menus::STUDIO, "Missing template")
                .unwrap()
                .is_empty()
        );
        for (label, name) in [
            ("New Starlock game", "starlock"),
            ("New Tidepost animation", "tidepost"),
        ] {
            let events = dispatch_file_item(menus::STUDIO, label).unwrap();
            assert_eq!(events, [Input::NewTemplate(name)]);
            let root = capture_dir();
            let mut s = flight();
            s.draft_dir.clone_from(&root);
            let mut backup = recovery::Backup::new(root.join("backup"), "original".into());
            s.update_with(&events, 0, |s, event| {
                s.switch_document(event, &mut backup, || unreachable!())
            });
            let project = root.join("project-1.vproj");
            let drawing = project.join("scene.json");
            let original = fs::read(&drawing).unwrap();
            let script = project.join("controller.vts");
            let code = fs::read_to_string(&script).unwrap();
            let before = s.compile_for_playback().unwrap();
            fs::write(&script, "invalid").unwrap();
            assert!(s.update(&[Key(116)], 0).status.contains("Reload failed"));
            assert!(!s.preview && s.compile_for_playback().unwrap() == before);
            let edited = if name == "starlock" {
                code.replace("Keyboard.UP", "Keyboard.TEMP")
                    .replace("Keyboard.DOWN", "Keyboard.UP")
                    .replace("Keyboard.TEMP", "Keyboard.DOWN")
            } else {
                code.replace("light.visible = true;", "light.visible = false;")
            };
            assert_ne!(edited, code);
            fs::write(&script, &edited).unwrap();
            s.update(&[Key(116)], 0);
            assert!(s.preview && s.compile_for_playback().unwrap() != before);
            if name == "starlock" {
                s.update(&[Input::Arrow("down".parse().unwrap())], 0);
                assert_eq!(
                    s.engine.active_position("ship"),
                    Some(Point { x: 63, y: 304 })
                );
            } else {
                assert_eq!(s.engine.visible("light"), Some(true));
                s.update(&[Input::Down(Point { x: 742, y: 86 }), Input::Up], 0);
                assert_eq!(s.engine.visible("light"), Some(false));
            }
            s.update(&[Key(32)], 0);
            s.update(&[Key(118)], 0);
            s.update(&[Key(122)], 0);
            assert_eq!(fs::read(&drawing).unwrap(), original);
            let copy = root.join("project-2.vproj");
            assert_eq!(
                fs::read_to_string(copy.join("controller.vts")).unwrap(),
                edited
            );
            let (reopened, _) = startup(Some(copy.into_os_string()), None, false).unwrap();
            let compiled = reopened.compile_for_playback().unwrap();
            assert!(compiled == s.compile_for_playback().unwrap());
            let expected = root.join("expected");
            vetorim_format::web::export_pair(&compiled, &expected).unwrap();
            for file in [
                "project.vplay",
                "Web/index.html",
                "Web/style.css",
                "Web/player.js",
            ] {
                assert_eq!(
                    fs::read(root.join("release-1").join(file)).unwrap(),
                    fs::read(expected.join(file)).unwrap()
                );
            }
            fs::remove_dir_all(root).unwrap();
        }
    }
    #[test]
    #[cfg(windows)]
    fn template_menu() {
        use Input::{Key, NewTemplate};
        use std::fs;
        let root = capture_dir();
        let backups = root.join("backup");
        let mut backup = recovery::Backup::new(backups.clone(), "original".into());
        let mut s = flight();
        s.draft_dir.clone_from(&root);
        let command = NewTemplate("starlock");
        let mut create = |studio: &mut Studio, input| {
            studio.update_with(&[input, Key(49)], 0, |s, c| {
                s.switch_document(c, &mut backup, || panic!("Unexpected picker"))
            })
        };
        s.recovered = true;
        assert!(create(&mut s, command).status.contains("Save your changes"));
        s.recovered = false;
        s.update(&[Key(49)], 0);
        assert!(create(&mut s, command).status.contains("Save your changes"));
        s.update(&[Input::Undo, Key(32)], 0);
        assert!(s.preview);
        s.update(&[command, Key(32)], 0);
        s.update(&[Input::Down(Point { x: 740, y: 110 })], 0);
        assert!(s.drag.is_some() || s.drag_start.is_some());
        s.update(&[command, Input::Up], 0);
        assert!(fs::read_dir(&root).unwrap().next().is_none());
        fs::write(root.join("project-1.vproj"), "keep").unwrap();
        fs::create_dir(root.join("project-2.vproj")).unwrap();
        s.draft_dir = root.join("project-1.vproj");
        let before = s.source.clone();
        create(&mut s, command);
        assert!(s.source == before && s.controller.is_none());
        s.draft_dir.clone_from(&root);
        for (name, index) in [("starlock", 3), ("tidepost", 4)] {
            let label = format!("project-{index}.vproj");
            let frame = create(&mut s, NewTemplate(name));
            assert!(frame.status.contains(&label), "{}", frame.status);
            let dir = root.join(label);
            assert!(s.controller_path == Some(dir.join("controller.vts")));
            assert!(s.source == s.saved && s.undo.is_empty() && !s.preview);
            let (copy, _) = startup(Some(dir.into_os_string()), None, false).unwrap();
            assert!(copy.compile_for_playback().unwrap() == s.compile_for_playback().unwrap());
            assert_eq!(
                s.controller.as_deref().unwrap(),
                fs::read_to_string(format!("../../examples/{name}.vts")).unwrap()
            );
        }
        assert_eq!(
            fs::read_to_string(root.join("project-1.vproj")).unwrap(),
            "keep"
        );
        assert_eq!(
            fs::read_dir(root.join("project-2.vproj")).unwrap().count(),
            0
        );
        backup.tick(&s.source, true, 2000).unwrap();
        let session = fs::read_dir(backups)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            fs::read_to_string(session.join("project")).unwrap(),
            project_key(&root.join("project-4.vproj/scene.json")).unwrap()
        );
        backup.finish().unwrap();
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    #[cfg(windows)]
    fn open_project_menu() {
        use Input::{Key, OpenProject};
        use std::fs;
        let root = capture_dir();
        let mut backup = recovery::Backup::new(root.join("backup"), "original".into());
        let mut s = flight()
            .with_controller(std::path::Path::new("../../examples/flight.vts"))
            .unwrap();
        s.draft_dir.clone_from(&root);
        s.update(&[Key(118)], 0);
        let project = root.join("project-1.vproj");
        let scene = project.join("scene.json");
        let script = project.join("controller.vts");
        let text = fs::read(&script).unwrap();
        let mut current = flight()
            .with_controller(std::path::Path::new("../../examples/tickets.vts"))
            .unwrap();
        current.draft_dir.clone_from(&root);
        let before = current.compile_for_playback().unwrap();
        let original = current.controller_path.clone();
        current.update(&[Key(32)], 0);
        current.update_with(&[OpenProject], 0, |_, _| panic!("preview picker"));
        current.update(&[Key(32), Key(49)], 0);
        assert!(current.source != current.saved);
        assert!(
            current
                .switch_document(OpenProject, &mut backup, || panic!("dirty picker"))
                .is_err()
        );
        current.update(&[Input::Undo], 0);
        fs::write(&script, "invalid").unwrap();
        for choice in [
            None,
            Some(root.join("scene.json")),
            Some(project.join("other.json")),
            Some(scene.clone()),
        ] {
            current.update_with(&[OpenProject, Key(49)], 0, |s, c| {
                s.switch_document(c, &mut backup, || Ok(choice.clone()))
            });
            assert!(
                current.controller_path == original
                    && current.compile_for_playback().unwrap() == before
            );
        }
        fs::write(&script, text).unwrap();
        current.update_with(&[OpenProject, Key(49)], 0, |s, c| {
            s.switch_document(c, &mut backup, || Ok(Some(scene.clone())))
        });
        assert!(current.controller_path.as_ref() == Some(&script) && current.draft_dir == root);
        assert!(current.compile_for_playback().unwrap() == s.compile_for_playback().unwrap());
        assert!(
            current
                .switch_document(Input::Open, &mut backup, || Ok(Some(scene)))
                .unwrap()
        );
        assert!(current.controller.is_none() && current.source == s.source);
        backup.finish().unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn save_project_snapshot() {
        use std::fs;
        let root = capture_dir();
        let script = root.join("tickets.vts");
        let original = include_bytes!("../../../examples/tickets.vts");
        fs::write(&script, original).unwrap();
        let mut s = flight();
        s.draft_dir.clone_from(&root);
        let f7 = Input::Key(118);
        assert!(s.update(&[f7], 0).status.contains("Attach a controller"));
        assert!(!root.join("project-1.vproj").exists());
        s.attach_controller(&script).unwrap();
        fs::write(&script, "external edit").unwrap();
        fs::write(root.join("project-1.vproj"), "keep").unwrap();
        fs::create_dir(root.join("project-2.vproj")).unwrap();
        s.selected = Some(0);
        s.update(&[Input::Key(67)], 0);
        let compiled = s.compile_for_playback().unwrap();
        let before = (
            s.source.clone(),
            s.saved.clone(),
            s.undo.clone(),
            s.redo.clone(),
            s.controller_path.clone(),
        );
        s.update(&[Input::Key(32), Input::Key(70)], 0);
        let frame = s.update(&[f7, Input::Key(32)], 0);
        assert!(
            frame.dirty && s.preview && s.paused && frame.status.contains("project-3.vproj"),
            "{}",
            frame.status
        );
        assert!(s.recovery_warning("denied").contains("project-3.vproj"));
        assert!(
            before
                == (
                    s.source.clone(),
                    s.saved.clone(),
                    s.undo.clone(),
                    s.redo.clone(),
                    s.controller_path.clone()
                )
        );
        assert_eq!(fs::read_to_string(script).unwrap(), "external edit");
        assert_eq!(
            fs::read_to_string(root.join("project-1.vproj")).unwrap(),
            "keep"
        );
        assert_eq!(
            fs::read_dir(root.join("project-2.vproj")).unwrap().count(),
            0
        );
        let project = root.join("project-3.vproj");
        assert_eq!(fs::read(project.join("controller.vts")).unwrap(), original);
        let (copy, _) = startup(Some(project.into_os_string()), None, false).unwrap();
        assert!(copy.source == s.source && copy.compile_for_playback().unwrap() == compiled);
        s.update(&[Input::Key(32)], 0);
        s.selected = s.source.objects.iter().position(|o| o.id == "sun");
        s.rename_selected("renamedSun").unwrap();
        assert!(s.update(&[f7], 0).status.contains("Project copy failed"));
        assert!(!root.join("project-4.vproj").exists());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn combined_export_from_studio() {
        use Input::Key;
        use std::fs;
        let root = capture_dir();
        let script = root.join("tickets.vts");
        fs::write(&script, include_bytes!("../../../examples/tickets.vts")).unwrap();
        let mut s = flight().with_controller(&script).unwrap();
        s.draft_dir.clone_from(&root);
        fs::write(root.join("release-1"), "keep").unwrap();
        fs::create_dir(root.join("release-2")).unwrap();
        fs::write(root.join("release-2/project.vplay"), "keep").unwrap();
        let down = Input::Down(Point { x: 740, y: 110 });
        let drag = Input::Drag(Point { x: 450, y: 180 });
        let frame = s.update(&[down, drag, Key(122), Key(46), Input::Up, Input::Undo], 0);
        assert!(frame.dirty && frame.status.contains("release-3"));
        assert!(s.drag.is_none() && s.drag_start.is_none() && s.undo.len() == 1);
        let before = (
            s.source.clone(),
            s.saved.clone(),
            s.selected,
            s.undo.clone(),
            s.redo.clone(),
        );
        let compiled = s.compile_for_playback().unwrap();
        let expected = root.join("expected");
        vetorim_format::web::export(&compiled, &expected).unwrap();
        let mut bytes = Vec::new();
        compiled.write_to(&mut bytes).unwrap();
        fs::write(&script, "bad revision").unwrap();
        s.update(
            &[
                Key(32),
                Input::Down(Point { x: 450, y: 180 }),
                Input::Up,
                Key(70),
                Key(89),
            ],
            0,
        );
        let frame = s.update(&[Key(122), Key(32)], 300);
        assert!(frame.dirty && s.preview && s.paused && frame.status.contains("release-4"));
        for hint in ["tickets:int = 1", "PAUSED", "release-4"] {
            assert!(frame.status.contains(hint), "{}", frame.status);
            assert!(s.recovery_warning("denied").contains(hint));
        }
        assert!(
            before
                == (
                    s.source.clone(),
                    s.saved.clone(),
                    s.selected,
                    s.undo.clone(),
                    s.redo.clone()
                )
        );
        for name in ["release-3", "release-4"] {
            let out = root.join(name);
            assert_eq!(fs::read(out.join("project.vplay")).unwrap(), bytes);
            for page in ["index.html", "player.js", "style.css"] {
                assert_eq!(
                    fs::read(out.join("Web").join(page)).unwrap(),
                    fs::read(expected.join(page)).unwrap()
                );
            }
        }
        assert_eq!(fs::read_to_string(root.join("release-1")).unwrap(), "keep");
        assert_eq!(
            fs::read_to_string(root.join("release-2/project.vplay")).unwrap(),
            "keep"
        );
        assert_eq!(fs::read_to_string(&script).unwrap(), "bad revision");
        s.update(&[Key(32)], 0);
        s.controller = Some("invalid".into());
        let failed = s.update(&[Key(122)], 0);
        assert!(failed.status.contains("Player + web failed") && !root.join("release-5").exists());
        assert!(s.recovery_warning("denied").contains("Player + web failed"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn web_export_from_studio() {
        use std::fs;
        let root = capture_dir();
        let script = root.join("tickets.vts");
        fs::write(&script, include_bytes!("../../../examples/tickets.vts")).unwrap();
        let mut s = flight().with_controller(&script).unwrap();
        s.draft_dir.clone_from(&root);
        let f6 = Input::Key(117);
        s.selected = Some(0);
        s.update(&[Input::Key(67)], 0);
        let saved = s.saved.clone();
        let source = s.source.clone();
        let history = s.undo.clone();
        let compiled = s.compile_for_playback().unwrap();
        let expected = root.join("expected");
        vetorim_format::web::export(&compiled, &expected).unwrap();
        fs::write(root.join("web-1"), "untouched").unwrap();
        fs::create_dir(root.join("web-2")).unwrap();
        fs::write(root.join("web-2/index.html"), "untouched").unwrap();
        fs::write(&script, "bad revision").unwrap();
        s.update(
            &[
                Input::Key(32),
                Input::Down(Point { x: 740, y: 110 }),
                Input::Up,
                Input::Key(70),
            ],
            0,
        );
        assert!(
            s.update(&[Input::Key(89)], 0)
                .status
                .contains("tickets:int = 1")
        );
        let frame = s.update(&[f6, Input::Key(32)], 0);
        assert!(frame.dirty && frame.status.contains("web-3") && s.preview && s.paused);
        assert!(s.recovery_warning("denied").contains("web-3"));
        assert!(s.recovery_warning("denied").contains("tickets:int = 1"));
        assert!(frame.status.contains("tickets:int = 1"));
        assert_eq!(s.watched_value().as_deref(), Some("tickets:int = 1"));
        assert!(s.source == source && s.saved == saved && s.undo == history);
        assert_eq!(fs::read_to_string(root.join("web-1")).unwrap(), "untouched");
        assert_eq!(
            fs::read_to_string(root.join("web-2/index.html")).unwrap(),
            "untouched"
        );
        assert_eq!(fs::read_to_string(&script).unwrap(), "bad revision");
        let actual = root.join("web-3");
        assert_eq!(fs::read_dir(&actual).unwrap().count(), 3);
        for file in ["index.html", "style.css", "player.js"] {
            assert_eq!(
                fs::read(actual.join(file)).unwrap(),
                fs::read(expected.join(file)).unwrap()
            );
        }
        s.update(&[Input::Key(32)], 0);
        s.source.objects[0].id = "renamed".into();
        let error = s.update(&[f6, Input::Key(46)], 0);
        assert!(error.status.contains("Web export failed:") && !root.join("web-4").exists());
        assert!(s.recovery_warning("denied").contains("Web export failed:"));
        assert_eq!(s.source.objects[0].id, "renamed");
        let mut inline =
            Studio::new(Scene::parse(include_bytes!("../../../examples/balloon.json")).unwrap())
                .unwrap();
        inline.draft_dir.clone_from(&root);
        let frame = inline.update(&[f6], 0);
        assert!(!frame.dirty && frame.status.contains("web-4"));
        let js = fs::read_to_string(root.join("web-4/player.js")).unwrap();
        assert!(js.contains("\"op\":\"toggle\"") && !js.contains("on_click"));
        for dir in [actual, expected, root.join("web-4")] {
            for file in ["index.html", "style.css", "player.js"] {
                fs::remove_file(dir.join(file)).unwrap();
            }
            fs::remove_dir(dir).unwrap();
        }
        fs::remove_file(script).unwrap();
        fs::remove_file(root.join("web-1")).unwrap();
        fs::remove_file(root.join("web-2/index.html")).unwrap();
        fs::remove_dir(root.join("web-2")).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn lantern_local_visibility() {
        let mut s = flight()
            .with_controller(std::path::Path::new("../../examples/lantern.vts"))
            .unwrap();
        let sun = Input::Down(Point { x: 740, y: 110 });
        let up = Input::Up;
        s.update(&[Input::Key(32), sun, up], 4100);
        assert_eq!(s.engine.visible("badge"), Some(false));
        s.update(&[sun, up], 4100);
        assert_eq!(
            s.engine.active_position("envelope"),
            Some(Point { x: 564, y: 142 })
        );
        s.update(
            &[Input::Down(Point { x: 649, y: 233 }), up, sun, up, sun, up],
            4100,
        );
        assert_eq!(s.engine.visible("badge"), Some(false));
        assert_eq!(
            s.engine.active_position("envelope"),
            Some(Point { x: 564, y: 142 })
        );
    }

    #[test]
    fn eclipse_preview() {
        let mut s = flight()
            .with_controller(std::path::Path::new("../../examples/eclipse.vts"))
            .unwrap();
        let source = s.source.clone();
        let linked = s.compile_for_playback().unwrap();
        let key = Input::Key;
        let sun = Input::Down(Point { x: 740, y: 110 });
        let before = s.update(&[key(32)], 0).figures.len();
        let hidden = s.update(&[sun, Input::Up], 4100);
        assert_eq!(hidden.figures.len() + 8, before);
        assert_eq!(s.engine.visible("badge"), Some(false));
        assert_eq!(
            s.engine.active_position("envelope"),
            Some(Point { x: 564, y: 142 })
        );
        assert!(s.compile_for_playback().unwrap() == linked);
        assert_eq!(s.update(&[key(82)], 0).figures.len(), before);
        let edit = s.update(&[sun, Input::Up, key(32)], 0);
        assert_eq!(edit.figures.len(), before);
        assert!(!edit.dirty && s.source == source && s.undo.is_empty());
    }

    #[test]
    fn inspect_click_owner() {
        let mut s = flight();
        let select = |s: &mut Studio, id: &str| {
            s.selected = s.source.objects.iter().position(|o| o.id == id)
        };
        let inspect = |s: &mut Studio| s.update(&[Input::Key(114)], 0).status;
        s.selected = None;
        assert!(inspect(&mut s).contains("Select a layer"));
        select(&mut s, "badge");
        assert!(inspect(&mut s).contains("No click handler"));
        let original = s.source.clone();
        let text = include_str!("../../../examples/dispatch.vts");
        s.controller = Some(text.into());
        s.controller_path = Some("does-not-exist.vts".into());
        assert!(inspect(&mut s).contains("L15 toggleTrack | Left | owner basket | from badge"));
        assert!(s.source == original && s.undo.is_empty() && s.redo.is_empty());
        assert_eq!(s.controller.as_deref(), Some(text));
        assert!(!s.preview && !s.update(&[], 0).dirty);
        select(&mut s, "envelope");
        assert!(inspect(&mut s).contains("L15 toggleTrack | Right | owner envelope"));
        select(&mut s, "panel");
        assert!(inspect(&mut s).contains("owner envelope | from panel"));
        select(&mut s, "sun");
        assert!(inspect(&mut s).contains("L20 home | owner sun"));
        s.targeting = true;
        s.message = "busy".into();
        assert!(inspect(&mut s).contains("busy") && s.targeting);
        s.targeting = false;
        s.update(&[Input::Key(32)], 0);
        assert!(!inspect(&mut s).contains("F3 |") && s.preview);
        s.update(&[Input::Key(32)], 0);
        s.recovered = true;
        let frame = s.update(&[Input::Key(114)], 0);
        assert!(frame.dirty && frame.status.contains("L20 home"));
        let warning = s.recovery_warning("denied");
        assert!(warning.contains("Press S to save") && warning.contains("F3 | L20 home"));
        s.recovered = false;
        s.rename_selected("sunset").unwrap();
        assert!(inspect(&mut s).contains("unknown scene object sun"));
        let warning = s.recovery_warning("denied");
        assert!(
            warning.contains("Press S to save") && warning.contains("unknown scene object sun")
        );
        assert!(!s.update(&[Input::Undo], 0).status.contains("F3 |"));
        assert!(inspect(&mut s).contains("L20 home"));
        let mut inline =
            Studio::new(Scene::parse(include_bytes!("../../../examples/balloon.json")).unwrap())
                .unwrap();
        select(&mut inline, "envelope");
        assert!(inspect(&mut inline).contains("Inline toggle envelope"));
    }

    #[test]
    fn public_score_in_preview() {
        let mut s = flight();
        let sun = Input::Down(Point { x: 740, y: 110 });
        let script = include_str!("../../../examples/airmail.vts");
        s.controller = Some(script.replace(
            "public var points",
            "private var hidden:int = 42; public var points",
        ));
        let first = s.update(&[Input::Key(32)], 0);
        assert!(first.status.contains("lives: 3   points: 0"));
        assert!(!first.status.contains("hidden"));
        assert!(s.update(&[sun, Input::Up], 0).status.contains("points: 25"));
        let paused = s.update(&[Input::Key(70), sun, Input::Up], 0);
        assert!(paused.status.contains("PAUSED") && paused.status.contains("points: 25"));
        assert!(s.update(&[Input::Key(82)], 0).status.contains("points: 0"));
    }

    #[test]
    fn watch_layer_input() {
        use Input::{Arrow as Press, Key, ShiftKey};
        let mut s = flight();
        s.insert_panel().unwrap();
        let root = capture_dir();
        s.draft_dir.clone_from(&root);
        s.bind_panel().unwrap();
        let watch = ShiftKey(89);
        let space = Key(32);
        let left = Press(Arrow::Left);
        let right = Press(Arrow::Right);
        s.selected = None;
        assert!(
            s.update(&[space, watch], 0)
                .status
                .contains("Select a layer")
        );
        let warning = s.recovery_warning("denied");
        for hint in [
            "Recovery failed",
            "Press S to save",
            Studio::SELECT_FOR_INPUT,
        ] {
            assert!(warning.contains(hint), "{warning}");
        }
        s.update(&[space], 0);
        s.selected = s.source.objects.iter().position(|o| o.id == "bar1");
        let before = (s.selected, s.source.clone(), s.undo.clone(), s.redo.clone());
        let state = |s: &mut Studio, events: &[Input]| s.update(events, 0).status;
        assert!(
            state(&mut s, &[watch, space, watch])
                .contains("bar1 | local=true enabled=true visible=true")
        );
        let blocked = "bar1 | local=true enabled=false by pausePad visible=true";
        assert!(state(&mut s, &[left]).contains(blocked));
        assert!(state(&mut s, &[Key(70), right]).contains(blocked));
        let warning = s.recovery_warning("denied");
        assert!(
            warning.contains(blocked) && warning.contains("Press S") && warning.contains("PAUSED")
        );
        assert!(state(&mut s, &[Key(70), right]).contains("enabled=true"));
        assert!(state(&mut s, &[left, Key(82)]).contains("enabled=true"));
        assert!(state(&mut s, &[Key(89)]).contains("pauses:int = 0"));
        assert!(state(&mut s, &[watch, left]).contains(blocked));
        assert!(!state(&mut s, &[watch]).contains("enabled="));
        state(&mut s, &[watch, Key(116)]);
        assert!(s.preview && !s.input_watch);
        state(&mut s, &[watch, space]);
        assert!(!s.input_watch && !s.preview);
        assert!(before == (s.selected, s.source.clone(), s.undo.clone(), s.redo.clone()));
        for (id, expected) in [
            (
                "pausePad",
                "local=false enabled=false by pausePad visible=true",
            ),
            (
                "amber",
                "local=true enabled=false by pausePad visible=false",
            ),
        ] {
            s.selected = s.source.objects.iter().position(|o| o.id == id);
            assert!(state(&mut s, &[space, watch, left]).contains(expected));
            state(&mut s, &[space]);
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn watch_controller_fields() {
        let mut s = flight();
        let y = Input::Key(89);
        let space = Input::Key(32);
        let sun = Input::Down(Point { x: 740, y: 110 });
        let f5 = Input::Key(116);
        let clear = Input::Up;
        let original = s.source.clone();
        assert!(
            s.update(&[space, y], 0)
                .status
                .contains("No script variables")
        );
        s.update(&[space], 0);
        s.controller=Some(include_str!("../../../examples/tickets.vts")
            .replace("private var tickets", "private var z:Boolean = true; private var a:Boolean = false; private var tickets")
            .replace("tickets++;", "tickets++; a = !a;"));
        let compiled = s.compile_for_playback().unwrap();
        assert!(s.update(&[y], 0).status.contains("VTS"));
        assert!(s.watch.is_none());
        assert!(
            s.update(&[space, y], 0)
                .status
                .contains("a:Boolean = false")
        );
        assert!(
            s.update(&[sun, clear], 100)
                .status
                .contains("a:Boolean = true")
        );
        assert_eq!(s.engine.elapsed_ms(), 100);
        assert!(s.update(&[y], 0).status.contains("z:Boolean = true"));
        assert!(s.update(&[y], 0).status.contains("tickets:int = 1"));
        let paused = s.update(&[Input::Key(70), sun, clear], 900);
        assert!(paused.status.contains("PAUSED") && paused.status.contains("tickets:int = 1"));
        assert!(
            s.update(&[Input::Key(82)], 0)
                .status
                .contains("tickets:int = 0")
        );
        assert!(!s.update(&[y], 0).status.contains("Y Next"));
        s.update(&[y, space], 0);
        assert!(s.watch.is_none() && s.undo.is_empty() && s.source == original);
        assert!(s.compile_for_playback().unwrap() == compiled);
        s.update(&[space, y], 0);
        s.controller_path = Some("../../examples/empty.json".into());
        assert!(s.update(&[f5], 0).status.contains("Reload failed"));
        assert_eq!(s.watch, Some(0));
        s.controller_path = Some("../../examples/tickets.vts".into());
        let frame = s.update(&[f5], 0);
        assert!(s.watch.is_none() && !frame.dirty && !frame.status.contains("Reload failed"));
        assert!(s.update(&[y], 0).status.contains("tickets:int = 0"));
    }

    #[test]
    fn controller_ticket_sessions() {
        let mut studio = flight();
        let tickets = include_str!("../../../examples/tickets.vts");
        studio.controller = Some(tickets.into());
        let sun = Input::Down(Point { x: 740, y: 110 });
        let balloon = Input::Down(Point { x: 185, y: 173 });
        let origin = Some(Point { x: 100, y: 82 });
        let far = Some(Point { x: 564, y: 142 });
        let original = studio.source.clone();
        let mut second = Engine::new(studio.compile_for_playback().unwrap()).unwrap();
        studio.update(
            &[
                Input::Key(32),
                balloon,
                Input::Up,
                sun,
                Input::Up,
                sun,
                Input::Up,
                balloon,
                Input::Up,
            ],
            4100,
        );
        assert_eq!(studio.engine.active_position("envelope"), far);
        second.click(Point { x: 185, y: 173 });
        second.click(Point { x: 185, y: 173 });
        second.advance(4100);
        assert_eq!(second.active_position("envelope"), origin);
        studio.update(&[sun, Input::Up, sun, Input::Up, Input::Key(82)], 0);
        studio.update(&[balloon, Input::Up, balloon, Input::Up], 4100);
        assert_eq!(studio.engine.active_position("envelope"), origin);
        assert!(studio.source == original);
        for (start, op, end) in [
            ("2147483647", "++", "-2147483648"),
            ("-2147483648", "--", "2147483647"),
        ] {
            let mut scene = flight();
            scene.controller = Some(
                tickets
                    .replace("int = 0", &format!("int = {start}"))
                    .replace("tickets++;", &format!("tickets{op};"))
                    .replace("tickets >= 2", &format!("tickets == {end}")),
            );
            scene.update(
                &[
                    Input::Key(32),
                    balloon,
                    Input::Up,
                    sun,
                    Input::Up,
                    balloon,
                    Input::Up,
                ],
                4100,
            );
            assert_eq!(scene.engine.active_position("envelope"), far);
        }
    }
    #[test]
    fn controller_boolean_sessions() {
        let script = std::path::Path::new("../../examples/clearance.vts");
        let mut s = flight().with_controller(script).unwrap();
        let original = s.source.clone();
        let compiled = s.compile_for_playback().unwrap();
        let mut independent = Engine::new(compiled.clone()).unwrap();
        let panel = Point { x: 185, y: 173 };
        let sun = Point { x: 740, y: 110 };
        let origin = Some(Point { x: 100, y: 82 });
        let far = Some(Point { x: 564, y: 142 });
        s.update(&[Input::Key(32), Input::Down(sun), Input::Up], 0);
        independent.click(panel);
        independent.advance(4100);
        assert_eq!(independent.active_position("envelope"), origin);
        let dir = capture_dir();
        let out = dir.join("fresh.vplay");
        s.save_to(&out, true).unwrap();
        assert!(Scene::read(&out).unwrap() == compiled && s.source == original);
        std::fs::remove_file(out).unwrap();
        std::fs::remove_dir(dir).unwrap();
        s.update(&[Input::Down(panel), Input::Up], 4100);
        assert_eq!(s.engine.active_position("envelope"), far);
        s.update(
            &[Input::Down(sun), Input::Up, Input::Key(32), Input::Key(32)],
            0,
        );
        s.update(&[Input::Down(panel), Input::Up], 4100);
        assert_eq!(s.engine.active_position("envelope"), origin);
        let mut initial = flight();
        initial.controller = Some(
            include_str!("../../../examples/clearance.vts")
                .replace("Boolean = false", "Boolean = true"),
        );
        initial.update(&[Input::Key(32), Input::Down(panel), Input::Up], 4100);
        assert_eq!(initial.engine.active_position("envelope"), far);
        initial.update(&[Input::Key(82)], 0);
        initial.update(&[Input::Down(panel), Input::Up], 4100);
        assert_eq!(initial.engine.active_position("envelope"), far);
    }
    #[test]
    fn controller_branch_preview() {
        let mut s = flight()
            .with_controller(std::path::Path::new("../../examples/mooring.vts"))
            .unwrap();
        s.handle(&Input::Key(32)).unwrap();
        let click = [Input::Down(Point { x: 185, y: 173 }), Input::Up];
        s.update(&click, 800);
        assert_eq!(
            s.engine.active_position("badge"),
            Some(Point { x: 174, y: 298 })
        );
        s.update(&click, 4100);
        assert_eq!(
            s.engine.active_position("badge"),
            Some(Point { x: 638, y: 364 })
        );
        s.update(&[Input::Down(Point { x: 650, y: 230 }), Input::Up], 800);
        assert_eq!(
            s.engine.active_position("envelope"),
            Some(Point { x: 564, y: 142 })
        );
        s.handle(&Input::Key(82)).unwrap();
        s.update(&[], 4100);
        assert_eq!(
            s.engine.active_position("badge"),
            Some(Point { x: 638, y: 364 })
        );
    }
    #[test]
    fn controller_arguments() {
        let parse = |p: &str, tail: &[&str]| {
            controller_arg(
                Some(p.as_ref()),
                &tail
                    .iter()
                    .map(std::ffi::OsString::from)
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(
            parse("file.json", &["--script", "my script.vts"])
                .unwrap()
                .unwrap(),
            std::path::Path::new("my script.vts")
        );
        assert!(parse("file.json", &[]).unwrap().is_none());
        for tail in [
            &["--script"][..],
            &["--script", "--script"],
            &["--other", "file"],
            &["--script", "file", "extra"],
        ] {
            assert!(parse("file.json", tail).is_err());
        }
        assert!(parse("--new", &["--script", "file"]).is_err());
        assert!(parse("--script", &[]).is_err());
    }
    #[test]
    fn controller_preview_and_export() {
        let dir = capture_dir();
        let script = dir.join("Flight.vts");
        std::fs::write(&script, include_bytes!("../../../examples/flight.vts")).unwrap();
        let mut s = flight().with_controller(&script).unwrap();
        let original = s.source.clone();
        std::fs::write(&script, b"changed by editor").unwrap();
        assert!(flight().with_controller(&script).is_err());
        assert!(s.update(&[Input::Key(32)], 0).status.contains("VTS"));
        assert!(s.preview);
        let click = Input::Down(Point { x: 185, y: 173 });
        s.update(&[click, Input::Up], 800);
        assert_eq!(
            s.engine.active_position("envelope"),
            Some(Point { x: 100, y: 82 })
        );
        assert_eq!(
            s.engine.active_position("badge"),
            Some(Point { x: 174, y: 304 })
        );
        s.update(&[Input::Down(Point { x: 740, y: 110 }), Input::Up], 0);
        assert_eq!(
            s.engine.active_position("badge"),
            Some(Point { x: 174, y: 298 })
        );
        s.update(&[], 4100);
        assert_eq!(
            s.engine.active_position("envelope"),
            Some(Point { x: 564, y: 142 })
        );
        let out = dir.join("flight.vplay");
        let json = dir.join("visual.json");
        s.save_to(&out, true).unwrap();
        assert!(s.save_to(&out, true).is_err());
        s.save_to(&json, false).unwrap();
        assert!(Scene::read(&json).unwrap() == original && s.source == original);
        let mut player = Engine::new(Scene::read(&out).unwrap()).unwrap();
        player.click(Point { x: 185, y: 173 });
        player.advance(800);
        assert_eq!(
            player.active_position("badge"),
            Some(Point { x: 174, y: 304 })
        );
        s.handle(&Input::Key(32)).unwrap();
        assert!(!s.preview && s.undo.is_empty());
        let i = s
            .source
            .objects
            .iter()
            .position(|o| o.id == "envelope")
            .unwrap();
        s.selected = Some(i);
        s.handle(&Input::ShiftKey(66)).unwrap();
        assert!(s.preview && s.paused);
        s.handle(&Input::Key(82)).unwrap();
        s.update(&[click, Input::Up], 800);
        assert_eq!(
            s.engine.active_position("envelope"),
            Some(Point { x: 100, y: 82 })
        );
        assert_eq!(std::fs::read(&script).unwrap(), b"changed by editor");
        for file in [json, out, script] {
            std::fs::remove_file(file).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn controller_relink_undo_and_switch() {
        let script = std::path::Path::new("../../examples/flight.vts");
        let mut mixed = flight();
        mixed.source.objects[0].on_click = Some("toggle envelope".into());
        assert!(mixed.with_controller(script).is_err());
        let mut s = flight().with_controller(script).unwrap();
        let dir = capture_dir();
        let mut backup = recovery::Backup::new(dir.clone(), "flight".into());
        s.selected = Some(0);
        for k in [71, 52, 81] {
            assert!(s.handle(&Input::Key(k)).is_err());
        }
        s.handle(&Input::Key(65)).unwrap();
        assert!(s.source.objects[0].motion.is_some() && s.source.objects[0].on_click.is_none());
        s.handle(&Input::Undo).unwrap();
        s.rename_selected("sunset").unwrap();
        let broken = s.source.clone();
        let before = s.undo.len();
        s.selected = s.source.objects.iter().position(|o| o.id == "envelope");
        for input in [Input::Key(32), Input::ShiftKey(66)] {
            assert!(s.handle(&input).unwrap_err().contains("sun"));
            assert!(!s.preview && s.source == broken && s.undo.len() == before);
            let status = s
                .update(&[input, Input::Arrow(Arrow::Left), Input::Undo], 0)
                .status;
            assert!(status.contains("sun"), "{status}");
            assert!(
                !s.preview && s.source == broken && s.undo.len() == before && s.redo.is_empty()
            );
        }
        let out = dir.join("broken.vplay");
        assert!(s.save_to(&out, true).is_err() && !out.exists());
        s.handle(&Input::Undo).unwrap();
        s.handle(&Input::Key(32)).unwrap();
        assert!(s.preview);
        s.handle(&Input::Key(32)).unwrap();
        assert!(
            !s.switch_document(Input::Open, &mut backup, || Ok(None))
                .unwrap()
        );
        assert!(s.controller.is_some());
        assert!(
            s.switch_document(Input::New, &mut backup, || unreachable!())
                .unwrap()
        );
        assert!(s.controller.is_none() && s.controller_path.is_none());
        assert!(s.handle(&Input::Key(116)).is_err());
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn svg_capture_inspection() {
        let scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let probe = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        let mut s = Studio::new(scene).unwrap();
        s.select_layer(probe).unwrap();
        assert!(s.handle(&Input::ShiftKey(86)).is_err());
        s.update(&[Input::Key(76), Input::ShiftKey(66)], 9999);
        assert!(s.paused && s.inspected_stop.is_some());
        let before = (s.inspected_stop, s.engine.elapsed_ms(), s.selected);
        let dir = capture_dir();
        s.draft_dir = dir.clone();
        let choose = |ext: &str| {
            assert_eq!(ext, "svg");
            s.numbered_frame(ext, 2)
        };
        assert_eq!(s.capture_svg(|_| Ok(None)).unwrap(), "Capture canceled");
        assert!(s.capture_svg(|_| Ok(Some(dir.join("wrong.bmp")))).is_err());
        assert!(!dir.join("wrong.bmp").exists());
        let first = dir.join("frame-1.svg");
        std::fs::write(&first, b"keep").unwrap();
        assert!(s.capture_svg(|_| Ok(Some(first.clone()))).is_err());
        assert_eq!(std::fs::read(&first).unwrap(), b"keep");
        s.capture_svg(choose).unwrap();
        assert!(choose("svg").is_err());
        assert_eq!(
            s.numbered_frame("bmp", 1).unwrap(),
            Some(dir.join("frame-1.bmp"))
        );
        let svg = std::fs::read_to_string(dir.join("frame-2.svg")).unwrap();
        assert!(svg.contains(r##"translate(426 71)" fill="#F4C753""##));
        assert_eq!(
            before,
            (s.inspected_stop, s.engine.elapsed_ms(), s.selected)
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn capture_preserves_preview() {
        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        let no_dialog = |_: &str| panic!("Unexpected dialog");
        let no_render = |_: &Engine| panic!("Unexpected render");
        assert!(s.capture_with(no_dialog, no_render).is_err());
        s.update(&[Input::Key(50), Input::Key(71), Input::Key(32)], 230);
        assert!(s.handle(&Input::ShiftKey(86)).is_err());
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
        s.capture_svg(|_| Ok(Some(dir.join("Victory")))).unwrap();
        let svg = std::fs::read_to_string(dir.join("Victory.svg")).unwrap();
        assert!(!svg.contains("translate("));
        assert!(state(&s) == won);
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
    #[test]
    fn capture_status_strip() {
        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        s.update(
            &[
                Input::Key(49),
                Input::Key(71),
                Input::Key(84),
                Input::Key(32),
                Input::SeekTenth(6),
            ],
            0,
        );
        for message in ["Captured frame-9999.bmp", "Frame capture limit reached"] {
            s.message = message.into();
            let visible: String = s.update(&[], 0).status.chars().take(120).collect();
            for part in [message, "PAUSED", "3000 ms", "0/1"] {
                assert!(visible.contains(part), "{visible}");
            }
        }
    }
    #[test]
    fn numbered_capture() {
        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        let dir = capture_dir();
        s.draft_dir = dir.clone();
        let first = dir.join("frame-1.bmp");
        std::fs::write(&first, b"original").unwrap();
        std::fs::create_dir(dir.join("frame-2.bmp")).unwrap();
        assert!(s.numbered_frame("bmp", 2).is_err());
        let output = dir.join("frame-3.bmp");
        s.update(
            &[
                Input::Key(49),
                Input::Key(65),
                Input::Key(32),
                Input::SeekTenth(5),
            ],
            0,
        );
        let before = s.source.clone();
        let choose = |_: &str| s.numbered_frame("bmp", 9999);
        assert!(
            s.capture_with(choose, |_| Err("No adapter".into()))
                .is_err()
        );
        assert!(!output.exists());
        s.capture_with(choose, |_| Ok(vec![0; 900 * 540 * 4]))
            .unwrap();
        assert!(std::fs::read(&output).unwrap().starts_with(b"BM"));
        assert_eq!(std::fs::read(&first).unwrap(), b"original");
        assert!(s.paused && s.engine.elapsed_ms() == 1000 && s.source == before);
        let race = s.capture_with(choose, |_| {
            std::fs::write(dir.join("frame-4.bmp"), b"other writer").unwrap();
            Ok(vec![0; 900 * 540 * 4])
        });
        assert!(race.is_err());
        assert_eq!(
            std::fs::read(dir.join("frame-4.bmp")).unwrap(),
            b"other writer"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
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
        s.draft_dir = dir.clone();
        let output = dir.join("frame-1.bmp");
        #[cfg(windows)]
        s.capture_with(|_| Ok(Some(output.clone())), render_capture)
            .unwrap();
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        s.handle(&Input::Capture).unwrap();
        assert!(s.paused && s.engine.elapsed_ms() == 1000);
        let data = std::fs::read(output).unwrap();
        let pixel = |x: usize, y: usize| {
            let i = 54 + ((539 - y) * 900 + x) * 3;
            &data[i..i + 3]
        };
        assert_eq!(pixel(450, 190), [0x66, 0x79, 0xff]);
        assert_eq!(pixel(450, 270), [0x39, 0x24, 0x18]);
        assert_eq!(pixel(450, 350), [0x39, 0x24, 0x18]);
        let mut scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let probe = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        scene.objects[probe].motion.as_mut().unwrap().weights = vec![1, 2, 1, 2];
        let mut orbit = Studio::new(scene).unwrap();
        orbit.select_layer(probe).unwrap();
        orbit.update(&[Input::Key(76), Input::ShiftKey(66)], 9999);
        assert!(orbit.paused && orbit.engine.elapsed_ms() == 800);
        let inspected = dir.join("inspected.bmp");
        orbit
            .capture_with(|_| Ok(Some(inspected.clone())), render_capture)
            .unwrap();
        let data = std::fs::read(inspected).unwrap();
        let i = 54 + ((539 - 78) * 900 + 450) * 3;
        assert_eq!(data[i..i + 3], [0x53, 0xc7, 0xf4]);
        orbit.update(&[Input::Key(76)], 9999);
        assert!(orbit.paused && orbit.engine.elapsed_ms() == 2400);
        let next = dir.join("next-stop.bmp");
        orbit
            .capture_with(|_| Ok(Some(next.clone())), render_capture)
            .unwrap();
        let data = std::fs::read(next).unwrap();
        let i = 54 + ((539 - 253) * 900 + 756) * 3;
        assert_eq!(data[i..i + 3], [0x53, 0xc7, 0xf4]);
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
    #[cfg(windows)]
    const ALIGNMENTS: [(usize, Arrow, &str, i32, i32); 4] = [
        (
            37,
            Arrow::Left,
            "Align to stage left\tCtrl+Shift+Left",
            0,
            410,
        ),
        (38, Arrow::Up, "Align to stage top\tCtrl+Shift+Up", 400, 0),
        (
            39,
            Arrow::Right,
            "Align to stage right\tCtrl+Shift+Right",
            800,
            410,
        ),
        (
            40,
            Arrow::Down,
            "Align to stage bottom\tCtrl+Shift+Down",
            400,
            500,
        ),
    ];

    #[cfg(windows)]
    #[test]
    #[ignore = "shows non-activating Windows Studio workspaces"]
    fn windows_alignment_guards() {
        use vetorim_render::WorkspaceStep::{Edit, Key};
        let key = |code| Key {
            code,
            ctrl: false,
            shift: false,
        };
        let mut attempts = Vec::new();
        for (code, direction, label, _, _) in ALIGNMENTS {
            let event = Input::AlignStage(direction);
            attempts.push((
                Key {
                    code,
                    ctrl: true,
                    shift: true,
                },
                event,
            ));
            attempts.push((Edit(label), event));
        }
        let mut base = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        base.objects[1].parent = Some("ball".into());
        base.objects[1].pos = Point { x: 90, y: 60 };
        let mut rotated = base.clone();
        rotated.objects[0].angle = 90;
        let mut scaled = base.clone();
        scaled.objects[0].scale_y_percent = 150;
        let mut cancelled = base.clone();
        let mut leaf = cancelled.objects[1].clone();
        leaf.id = "leaf".into();
        leaf.parent = Some("resetButton".into());
        leaf.pos = Point { x: 50, y: 50 };
        cancelled.objects.push(leaf);
        let mut grandparent = cancelled.clone();
        grandparent.objects[0].angle = 90;
        cancelled.objects[0].scale_x_percent = 200;
        cancelled.objects[1].scale_x_percent = 50;

        for (name, scene) in [
            ("preview", base),
            ("rotation", rotated),
            ("scale", scaled),
            ("rotated grandparent", grandparent),
            ("opposing scales", cancelled),
        ] {
            let preview = name == "preview";
            let selected = scene.objects.len() - 1;
            let mut studio = Studio::new(scene.clone()).unwrap();
            studio.update(
                &[Input::Key(9), Input::Key(67), Input::Key(67), Input::Undo],
                0,
            );
            let source = studio.source.clone();
            let undo = studio.undo.clone();
            let redo = studio.redo.clone();
            assert_eq!((undo.len(), redo.len()), (1, 1));
            assert!(undo[0].0 == scene && redo[0].0 != source);
            let mut control = Studio::new(source.clone()).unwrap();
            control.update(&[Input::Key(9)], 0);
            let mut script = vec![];
            if preview {
                script.push((key(32), Input::Key(32)));
                script.extend_from_slice(&attempts);
                script.push((key(70), Input::Key(70)));
                script.extend_from_slice(&attempts);
                script.push((key(32), Input::Key(32)));
            } else {
                script.extend_from_slice(&attempts);
            }
            let steps = script.iter().map(|row| vec![row.0]).collect();
            let pause_step = attempts.len() + 1;
            let exit_step = 2 * pause_step;
            let mut expected = script.into_iter().enumerate();
            vetorim_render::exercise_workspace(menus::STUDIO, steps, |inputs| {
                let (index, (_, event)) = expected.next().unwrap();
                assert_eq!(inputs, &[event], "{name} step {index}");
                let aligning = matches!(event, Input::AlignStage(_));
                let before = studio.engine.frame();
                // Each rejected command must produce its own diagnostic.
                studio.message.clear();
                let reference = control.update(if aligning { &[] } else { inputs }, 50);
                let frame = studio.update(inputs, 50);
                assert!(studio.source == source && studio.undo == undo && studio.redo == redo);
                assert_eq!(studio.selected, Some(selected));
                assert_eq!(studio.preview, preview && index < exit_step);
                assert_eq!(
                    studio.paused,
                    preview && (pause_step..exit_step).contains(&index)
                );
                assert_eq!(frame.selected, (!studio.preview).then_some(selected));
                assert!(frame.figures == reference.figures, "{name} step {index}");
                if aligning {
                    assert_eq!(frame.figures != before, studio.preview && !studio.paused);
                }
                if preview {
                    assert!(studio.message.is_empty(), "{}", studio.message);
                } else {
                    let reason = "Reset layer and ancestor rotation and scale before alignment";
                    assert_eq!(studio.message, reason);
                    assert!(frame.status.contains(reason));
                }
                (frame, studio.preview_timeline(), menus::workspace(&studio))
            })
            .unwrap();
            assert!(expected.next().is_none());
            studio.update(&[Input::Redo], 0);
            assert!(studio.source == redo[0].0);
            studio.update(&[Input::Undo, Input::Undo], 0);
            assert!(studio.source == scene);
            studio.update(&[Input::Redo], 0);
            assert!(studio.source == source && studio.undo == undo && studio.redo == redo);
        }
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "shows a non-activating Windows Studio workspace"]
    fn windows_alignment_delivery() {
        use vetorim_render::WorkspaceStep::{Edit, Key};
        let mut source = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        source.objects[1].parent = Some("ball".into());
        source.objects[1].pos = Point { x: 220, y: 190 };
        let mut studio = Studio::new(source.clone()).unwrap();
        let origin = Point { x: 400, y: 410 };
        let key = |code, ctrl, shift| Key { code, ctrl, shift };
        let mut script = vec![(key(9, false, false), Input::Key(9), origin)];
        for (code, direction, label, x, y) in ALIGNMENTS {
            let target = Point { x, y };
            let align = Input::AlignStage(direction);
            let undo = key(90, true, false);
            let redo = key(89, true, false);
            script.extend([
                (key(code, true, true), align, target),
                (undo, Input::Undo, origin),
                (redo, Input::Redo, target),
                (undo, Input::Undo, origin),
                (Edit(label), align, target),
                (Edit("Undo\tCtrl+Z"), Input::Undo, origin),
                (Edit("Redo\tCtrl+Y"), Input::Redo, target),
                (Edit("Undo\tCtrl+Z"), Input::Undo, origin),
            ]);
        }
        let steps = script.iter().map(|row| vec![row.0]).collect();
        let mut expected = script.into_iter();
        vetorim_render::exercise_workspace(menus::STUDIO, steps, |inputs| {
            let (_, event, world) = expected.next().unwrap();
            assert_eq!(inputs, &[event]);
            let frame = studio.update(inputs, 0);
            let mut scene = source.clone();
            scene.objects[1].pos = Point {
                x: world.x - 180,
                y: world.y - 220,
            };
            assert!(studio.source == scene);
            assert_eq!(studio.engine.world_pos(1), Some(world));
            assert_eq!(frame.selected, Some(1));
            assert_eq!(frame.figures[1].pos, world);
            assert_eq!(frame.figures[1].rgb, 0xff9467);
            assert_eq!(studio.selected, Some(1));
            assert_eq!(studio.undo.len(), usize::from(world != origin));
            assert_eq!(studio.redo.len(), usize::from(event == Input::Undo));
            (frame, studio.preview_timeline(), menus::workspace(&studio))
        })
        .unwrap();
        assert!(expected.next().is_none());
        assert!(studio.source == source);
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "shows non-activating Windows Studio workspaces"]
    fn windows_alignment_transitions() {
        use vetorim_render::WorkspaceStep::{Edit, Key, Playback};
        let mut source = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        source.objects[1].parent = Some("ball".into());
        source.objects[1].pos = Point { x: 220, y: 190 };
        let origin = Point { x: 400, y: 410 };
        let key = |code, ctrl, shift| Key { code, ctrl, shift };
        let space = (key(32, false, false), Input::Key(32));
        let toggle = (Playback("Preview or edit\tSpace"), Input::Key(32));
        let pause = (Playback("Pause or resume preview\tF"), Input::Key(70));
        let undo = (key(90, true, false), Input::Undo);
        let redo = (key(89, true, false), Input::Redo);
        let menu_undo = (Edit("Undo\tCtrl+Z"), Input::Undo);
        let menu_redo = (Edit("Redo\tCtrl+Y"), Input::Redo);
        for (i, &(code, dir, label, x, y)) in ALIGNMENTS.iter().enumerate() {
            let (other, opposite, other_label, bx, by) = ALIGNMENTS[(i + 2) % 4];
            let a = Point { x, y };
            let b = Point { x: bx, y: by };
            let key_a = (key(code, true, true), Input::AlignStage(dir));
            let key_b = (key(other, true, true), Input::AlignStage(opposite));
            let menu_a = (Edit(label), Input::AlignStage(dir));
            let menu_b = (Edit(other_label), Input::AlignStage(opposite));
            let mut studio = Studio::new(source.clone()).unwrap();
            studio.update(&[Input::Key(9)], 0);
            // Each row is one message pump drain and one update. History is oldest first.
            let editing = (false, false);
            let playing = (true, false);
            let paused = (true, true);
            let (cross_code, cross, _, _, _) = ALIGNMENTS[(i + 1) % 4];
            let cross_key = (key(cross_code, true, true), Input::AlignStage(cross));
            let script = [
                (vec![key_a, toggle, key_b], playing, a, vec![origin], vec![]),
                (
                    vec![menu_b, undo, pause, key_b],
                    paused,
                    a,
                    vec![origin],
                    vec![],
                ),
                (
                    vec![menu_b, space, menu_undo],
                    editing,
                    origin,
                    vec![],
                    vec![a],
                ),
                (vec![space, menu_b, redo], playing, origin, vec![], vec![a]),
                (vec![key_b, toggle, redo], editing, a, vec![origin], vec![]),
                (
                    vec![undo, menu_b, space, menu_a],
                    playing,
                    b,
                    vec![origin],
                    vec![],
                ),
                (
                    vec![pause, cross_key, toggle, key_a],
                    editing,
                    a,
                    vec![origin, b],
                    vec![],
                ),
                (vec![menu_undo, undo], editing, origin, vec![], vec![a, b]),
                (vec![redo, menu_redo], editing, a, vec![origin, b], vec![]),
                (
                    vec![undo, toggle, menu_a, space, menu_undo],
                    editing,
                    origin,
                    vec![],
                    vec![a, b],
                ),
                (
                    vec![toggle, key_b, pause],
                    paused,
                    origin,
                    vec![],
                    vec![a, b],
                ),
                (
                    vec![menu_b, space, menu_a],
                    editing,
                    a,
                    vec![origin],
                    vec![],
                ),
                (
                    vec![menu_undo, space, menu_a, toggle],
                    editing,
                    origin,
                    vec![],
                    vec![a],
                ),
            ];
            let batches = script
                .iter()
                .map(|row| row.0.iter().map(|p| p.0).collect())
                .collect();
            let snapshot = |world: Point| {
                let mut scene = source.clone();
                scene.objects[1].pos = Point {
                    x: world.x - 180,
                    y: world.y - 220,
                };
                (scene, Some(1))
            };
            let mut expected = script.into_iter().enumerate();
            vetorim_render::exercise_workspace(menus::STUDIO, batches, |inputs| {
                let (index, (events, (preview, paused), world, back, forward)) =
                    expected.next().unwrap();
                let events: Vec<_> = events.iter().map(|p| p.1).collect();
                assert_eq!(inputs, events, "direction {i} batch {index}");
                // Freeze time to distinguish edits from motion of the parent.
                let frame = studio.update(inputs, 0);
                assert_eq!((studio.preview, studio.paused), (preview, paused));
                assert_eq!(studio.selected, Some(1));
                assert_eq!(frame.selected, (!preview).then_some(1));
                assert_eq!(frame.dirty, world != origin);
                assert!(studio.source == snapshot(world).0);
                assert_eq!(studio.engine.world_pos(1), Some(world));
                assert_eq!(frame.figures[1].pos, world);
                assert!(studio.undo == back.into_iter().map(snapshot).collect::<Vec<_>>());
                assert!(studio.redo == forward.into_iter().map(snapshot).collect::<Vec<_>>());
                (frame, studio.preview_timeline(), menus::workspace(&studio))
            })
            .unwrap();
            assert!(expected.next().is_none());
        }
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "shows non-activating Windows Studio workspaces"]
    fn windows_script_start_failure() {
        use vetorim_render::WorkspaceStep::{Edit, Key, Playback};
        let key = |code, ctrl, shift| Key { code, ctrl, shift };
        let space = (key(32, false, false), Input::Key(32));
        let left = (key(37, true, true), Input::AlignStage(Arrow::Left));
        let right = (Edit(ALIGNMENTS[2].2), Input::AlignStage(Arrow::Right));
        let tab = (key(9, false, false), Input::Key(9));
        let undo = (key(90, true, false), Input::Undo);
        let redo = (key(89, true, false), Input::Redo);
        let menu_undo = (Edit("Undo\tCtrl+Z"), Input::Undo);
        let menu_redo = (Edit("Redo\tCtrl+Y"), Input::Redo);
        let path = std::path::Path::new("../../examples/flight.vts");
        for start in [
            space,
            (Playback("Preview or edit\tSpace"), Input::Key(32)),
            (key(66, false, true), Input::ShiftKey(66)),
            (
                Playback("Inspect selected destination\tShift+B"),
                Input::ShiftKey(66),
            ),
            (key(116, false, false), Input::Key(116)),
            (Playback("Reload controller and play\tF5"), Input::Key(116)),
        ] {
            let mut studio = flight().with_controller(path).unwrap();
            let controller = studio.controller.clone();
            let controller_path = studio.controller_path.clone();
            let original = studio.source.clone();
            let layer = original
                .objects
                .iter()
                .position(|o| o.id == "envelope")
                .unwrap();
            let selected = Some(layer);
            studio.selected = selected;
            studio.rename_selected("renamedEnvelope").unwrap();
            let broken = studio.source.clone();
            let mut aligned = broken.clone();
            aligned.objects[layer].pos.x = 0;
            let inspect = start.1 == Input::ShiftKey(66);
            let script = [
                vec![left, start, right, tab],
                vec![menu_undo, start, redo, right],
                vec![start, menu_redo, undo, tab],
                // Repair the binding before retrying in the same update.
                vec![undo, start],
                vec![space, menu_redo],
                vec![menu_undo, space],
            ];
            let batches = script
                .iter()
                .map(|row| row.iter().map(|p| p.0).collect())
                .collect();
            let mut expected = script.into_iter().enumerate();
            vetorim_render::exercise_workspace(menus::STUDIO, batches, |inputs| {
                let (index, row) = expected.next().unwrap();
                let events: Vec<_> = row.iter().map(|p| p.1).collect();
                assert_eq!(inputs, events, "start {:?}, batch {index}", start.1);
                // A stale message must not satisfy a second failure.
                studio.message.clear();
                let frame = studio.update(inputs, if index <= 2 { 800 } else { 0 });
                let preview = matches!(index, 3 | 5);
                let inspecting = inspect && index == 3;
                assert_eq!((studio.preview, studio.paused), (preview, inspecting));
                assert_eq!(studio.inspected_stop, inspecting.then_some(0));
                assert_eq!(studio.selected, selected);
                assert_eq!(frame.selected, if preview { None } else { selected });
                assert_eq!(frame.dirty, !preview);
                assert!(studio.saved == original);
                assert_eq!(studio.controller, controller);
                assert_eq!(studio.controller_path, controller_path);
                let (scene, back, forward) = match index {
                    0 => (&aligned, vec![&original, &broken], vec![]),
                    1 | 2 | 4 => (&broken, vec![&original], vec![&aligned]),
                    3 | 5 => (&original, vec![], vec![&aligned, &broken]),
                    _ => unreachable!(),
                };
                let snapshots = |stack: Vec<&Scene>| {
                    stack
                        .into_iter()
                        .map(|s| (s.clone(), selected))
                        .collect::<Vec<_>>()
                };
                assert!(studio.source == *scene);
                assert!(studio.undo == snapshots(back));
                assert!(studio.redo == snapshots(forward));
                if index <= 2 {
                    assert!(
                        studio.message.contains("unknown scene object envelope"),
                        "{}",
                        studio.message
                    );
                    assert_eq!(
                        studio.message.starts_with("Reload failed:"),
                        start.1 == Input::Key(116)
                    );
                    assert!(frame.status.contains(&studio.message));
                } else if preview {
                    assert!(studio.message.is_empty());
                    assert!(frame.status.contains("VTS"));
                }
                let mut reference = load(scene).unwrap();
                if inspecting {
                    reference.advance(4100);
                }
                assert!(frame.figures == reference.frame());
                (frame, studio.preview_timeline(), menus::workspace(&studio))
            })
            .unwrap();
            assert!(expected.next().is_none());

            // The recovered Flight click handler stops the envelope, not the basket.
            let click = Input::Down(Point { x: 185, y: 173 });
            studio.update(&[click, Input::Up], 800);
            assert_eq!(
                studio.engine.active_position("envelope"),
                Some(Point { x: 100, y: 82 })
            );
            assert_eq!(
                studio.engine.active_position("badge"),
                Some(Point { x: 174, y: 304 })
            );
            studio.update(&[click, Input::Up], 800);
            assert!(studio.engine.active_position("envelope").unwrap().x > 100);
            assert!(studio.source == original && studio.saved == original);
        }
    }

    struct ScratchController(std::path::PathBuf);
    impl Drop for ScratchController {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(self.0.join("controller.vts"));
            let _ = std::fs::remove_dir(&self.0);
        }
    }

    fn check_daybreak(engine: &Engine, ms: u64, changes: i32, ticks: i32) {
        use vetorim_engine::ScriptValue;
        assert_eq!(engine.elapsed_ms(), ms);
        for (name, value) in [
            ("changes", changes),
            ("seen", i32::from(changes > 0)),
            ("ticks", ticks),
        ] {
            assert!(
                engine
                    .script_fields()
                    .any(|field| field == (name, ScriptValue::Int(value))),
                "{name} at {ms} ms"
            );
        }
        assert_eq!(
            engine.active_position("sun"),
            Some(Point {
                x: match changes {
                    0 => 675,
                    1 | 2 => 575,
                    3 => 525,
                    _ => panic!("unexpected cue count"),
                },
                y: if changes < 2 { 45 } else { 135 },
            })
        );
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "shows non-activating Windows Studio workspaces"]
    fn windows_long_reload() {
        use vetorim_render::WorkspaceStep::{Key, Playback};
        let dir = ScratchController(capture_dir());
        let path = dir.0.join("controller.vts");
        let old = include_str!("../../../examples/daybreak.vts");
        let new = include_str!("../../../examples/sun-clock.vts");
        let key = |code| Key {
            code,
            ctrl: false,
            shift: false,
        };
        let leave = Playback("Preview or edit\tSpace");
        for reload in [key(116), Playback("Reload controller and play\tF5")] {
            std::fs::write(&path, old).unwrap();
            let mut studio = flight().with_controller(&path).unwrap();
            studio.selected = Some(0);
            studio.update(
                &[Input::Key(67), Input::Key(67), Input::Undo, Input::Key(32)],
                0,
            );
            let original = studio.source.clone();
            let saved = studio.saved.clone();
            let undo = studio.undo.clone();
            let redo = studio.redo.clone();
            assert_eq!((undo.len(), redo.len()), (1, 1));
            assert!(studio.preview && studio.engine.advance_before_input());
            let mut control = Engine::new(studio.compile_for_playback().unwrap()).unwrap();
            studio.update(&[], 19);
            control.advance(19);
            std::fs::write(&path, "invalid script").unwrap();
            // At 6000 ms the periodic tick is dropped but the dip cue still fires.
            // The 6200 ms cue follows in the same update. No tick is owed later.
            let cases = [
                (6481, 6500, 5),
                (499, 6999, 5),
                (1, 7000, 6),
                (6000, 13000, 11),
                (1000, 14000, 12),
            ];
            let mut delivered = 0;
            let batches = vec![vec![reload, key(82), leave]; cases.len() + 1];
            vetorim_render::exercise_workspace(menus::STUDIO, batches, |inputs| {
                assert_eq!(inputs, &[Input::Key(116), Input::Key(82), Input::Key(32)]);
                studio.message.clear();
                let frame = if let Some(&(interval, ms, ticks)) = cases.get(delivered) {
                    let frame = studio.update(inputs, interval);
                    assert!(
                        frame.status.contains("Reload failed: 1:1"),
                        "{}",
                        frame.status
                    );
                    assert_eq!(studio.controller.as_deref(), Some(old));
                    check_daybreak(&studio.engine, ms, 3, ticks);
                    // An uncapped sequence reaches identical motion and cue positions,
                    // but has one timer event for every full second.
                    for offset in (0..interval).step_by(1000) {
                        control.advance((interval - offset).min(1000));
                    }
                    check_daybreak(&control, ms, 3, (ms / 1000) as i32);
                    assert!(frame.figures == control.frame());
                    frame
                } else {
                    std::fs::write(&path, new).unwrap();
                    let frame = studio.update(inputs, 6500);
                    assert_eq!(studio.controller.as_deref(), Some(new));
                    assert!(studio.message.is_empty());
                    assert_eq!(studio.engine.elapsed_ms(), 0);
                    frame
                };
                delivered += 1;
                assert!(studio.preview && !studio.paused && frame.dirty);
                assert_eq!(studio.selected, Some(0));
                assert!(studio.source == original && studio.saved == saved);
                assert!(studio.undo == undo && studio.redo == redo);
                (frame, studio.preview_timeline(), menus::workspace(&studio))
            })
            .unwrap();
            assert_eq!(delivered, cases.len() + 1);
            studio.update(&[], 60);
            assert_eq!(
                studio.engine.active_position("sun"),
                Some(Point { x: 672, y: 45 })
            );
        }
        let scratch = dir.0.clone();
        drop(dir);
        assert!(!scratch.exists());
    }

    fn collectible_daybreak() -> String {
        include_str!("../../../examples/daybreak.vts")
            .replace("public var sun:Sprite;", "public var sun:Sprite; public var peak1:Sprite;")
            .replace("sun.addEventListener", "peak1.addEventListener(MouseEvent.CLICK, take); sun.addEventListener")
            .replace("private function rise", "private function take(event:MouseEvent):void { peak1.collect(); } private function rise")
    }

    fn long_daybreak() -> String {
        collectible_daybreak()
            .replace("DAWN:int = 50;", "DAWN:int = 300;")
            .replace("dip, 300", "dip, 290")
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
                let mut studio = mixer_preview();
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
                        let frame = studio.update(inputs, 0);
                        let state = &studio.engine;
                        for ((thumb, field, y), value) in [(first, a), (second, b)] {
                            assert_eq!(
                                state.active_position(thumb),
                                Some(vetorim_format::Point {
                                    x: 180 + 5 * value,
                                    y: y - 20
                                }),
                                "{thumb} at step {step}, release first={release_first}"
                            );
                            assert!(
                                state
                                    .script_fields()
                                    .any(|f| f == (field, vetorim_engine::ScriptValue::Int(value))),
                                "{field} at step {step}, release first={release_first}"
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
        check_slider_focus(vetorim_render::SliderFocus::AfterPress);
    }

    #[test]
    #[cfg(windows)]
    fn windows_slider_focus_between_moves() {
        check_slider_focus(vetorim_render::SliderFocus::BetweenMoves);
    }

    #[test]
    #[cfg(windows)]
    fn windows_slider_focus_round_trip() {
        check_slider_focus(vetorim_render::SliderFocus::RestoreBetweenMoves);
    }

    #[cfg(all(test, windows))]
    fn check_slider_focus(focus: vetorim_render::SliderFocus) {
        let move_before_loss = focus != vetorim_render::SliderFocus::AfterPress;
        let retained = if move_before_loss { 85 } else { 70 };
        let speed = ("speedKnob", "pace", 170);
        let light = ("lightKnob", "glow", 305);
        for (first, second) in [(speed, light), (light, speed)] {
            for late in [false, true] {
                let mut studio = mixer_preview();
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
                vetorim_render::exercise_slider_focus(first.2, second.2, late, focus, |inputs| {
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
                    let frame = studio.update(inputs, 0);
                    let state = &studio.engine;
                    for ((thumb, field, y), value) in [(first, a), (second, b)] {
                        assert_eq!(
                            state.active_position(thumb),
                            Some(vetorim_format::Point {
                                x: 180 + 5 * value,
                                y: y - 20
                            }),
                            "{thumb} at step {step}, late={late}"
                        );
                        assert!(
                            state
                                .script_fields()
                                .any(|f| f == (field, vetorim_engine::ScriptValue::Int(value))),
                            "{field} at step {step}, late={late}"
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
    fn windows_slider_late_release() {
        let speed = ("speedKnob", "pace", 170);
        let light = ("lightKnob", "glow", 305);
        for (first, second) in [(speed, light), (light, speed)] {
            let mut studio = mixer_preview();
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
                let frame = studio.update(inputs, 0);
                let state = &studio.engine;
                for ((thumb, field, y), value) in [(first, a), (second, b)] {
                    assert_eq!(
                        state.active_position(thumb),
                        Some(vetorim_format::Point {
                            x: 180 + 5 * value,
                            y: y - 20
                        }),
                        "{thumb} at step {step}"
                    );
                    assert!(
                        state
                            .script_fields()
                            .any(|f| f == (field, vetorim_engine::ScriptValue::Int(value))),
                        "{field} at step {step}"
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
                let mut studio = mixer_preview();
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
                    let frame = studio.update(inputs, 0);
                    let state = &studio.engine;
                    for ((thumb, field, y), value) in [(first, a), (second, b)] {
                        assert_eq!(
                            state.active_position(thumb),
                            Some(vetorim_format::Point {
                                x: 180 + 5 * value,
                                y: y - 20
                            }),
                            "{thumb} at step {step}, late releases={late:?}"
                        );
                        assert!(
                            state
                                .script_fields()
                                .any(|f| f == (field, vetorim_engine::ScriptValue::Int(value))),
                            "{field} at step {step}"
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
                let mut studio = mixer_preview();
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
                    let frame = studio.update(inputs, 0);
                    let state = &studio.engine;
                    for ((thumb, field, y), value) in [(first, a), (second, b)] {
                        assert_eq!(
                            state.active_position(thumb),
                            Some(vetorim_format::Point {
                                x: 180 + 5 * value,
                                y: y - 20
                            }),
                            "{thumb} at step {step}, late release={late_release}"
                        );
                        assert!(
                            state
                                .script_fields()
                                .any(|f| f == (field, vetorim_engine::ScriptValue::Int(value))),
                            "{field} at step {step}"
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
    fn mixer_preview() -> Studio {
        let scene = Scene::parse(include_bytes!("../../../examples/mixer.json")).unwrap();
        let mut studio = Studio::new(scene)
            .unwrap()
            .with_controller(std::path::Path::new(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../examples/mixer.vts"
            )))
            .unwrap();
        studio.update(&[Input::Key(32)], 0);
        assert!(studio.preview);
        studio
    }

    #[test]
    #[cfg(windows)]
    fn windows_slider_transfer() {
        let mut studio = mixer_preview();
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
                let frame = studio.update(inputs, 0);
                let state = &studio.engine;
                assert_eq!(
                    state.active_position("speedKnob"),
                    Some(vetorim_format::Point { x, y: 150 }),
                    "step {step}, inputs {inputs:?}"
                );
                assert!(
                    state
                        .script_fields()
                        .any(|f| f == ("pace", vetorim_engine::ScriptValue::Int((x - 180) / 5)))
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
        let dir = ScratchController(capture_dir());
        let mut studio = combined_preview(&dir);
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
                let frame = studio.update(inputs, ms);
                let state = &studio.engine;
                let won = step >= 2 && retry_ms == 0;
                let expired = step >= 2 && retry_ms == 1;
                assert!(!studio.paused);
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
            studio.update(&[Input::Key(82)], 0);
            assert_eq!(studio.engine.score(), (0, 2));
            assert_eq!(studio.engine.remaining_ms(), Some(6000));
        }
    }

    #[test]
    #[cfg(windows)]
    fn windows_interrupted_click() {
        let dir = ScratchController(capture_dir());
        let mut studio = combined_preview(&dir);
        let press = vetorim_format::Point { x: 290, y: 350 };
        let other = vetorim_format::Point { x: 700, y: 350 };
        let click = [Input::Down(other), Input::Up];
        for partial in [false, true] {
            for release_away in [false, true] {
                for away_ms in [0, 1] {
                    if partial {
                        studio.update(&click, 0);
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
                            let frame = studio.update(inputs, ms);
                            let state = &studio.engine;
                            let won = partial || (step >= 5 && away_ms == 0);
                            let expired = !partial && step >= 1 && away_ms == 1;
                            assert!(!studio.paused);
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
                            for (name, value) in [("ticks", 5), ("changes", 1), ("seen", 0)] {
                                assert!(
                                    state
                                        .script_fields()
                                        .any(|f| f
                                            == (name, vetorim_engine::ScriptValue::Int(value)))
                                );
                            }
                            step += 1;
                            frame
                        },
                    )
                    .unwrap();
                    assert_eq!(step, 8);
                    studio.update(&[Input::Key(82)], 0);
                    assert_eq!(studio.engine.score(), (0, 2));
                    assert_eq!(studio.engine.remaining_ms(), Some(6000));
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

    #[cfg(windows)]
    fn check_focus_resume(pointer: bool) {
        let dir = ScratchController(capture_dir());
        let mut studio = combined_preview(&dir);
        let left = Input::Arrow("left".parse().unwrap());
        let click = [
            Input::Down(vetorim_format::Point { x: 700, y: 350 }),
            Input::Up,
        ];
        for partial in [false, true] {
            for retry_ms in [0, 1] {
                if partial {
                    studio.update(&click, 0);
                }
                let toggle = [Input::Key(70)];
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
                    let frame = studio.update(inputs, ms);
                    let state = &studio.engine;
                    let collected = step >= 6 && retry_ms == 0;
                    let won = partial && collected;
                    let expired = !won && (step == 7 || (step == 6 && retry_ms == 1));
                    assert_eq!(studio.paused, step < 5);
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
                    for (name, value) in [("ticks", 5), ("changes", 1), ("seen", 0)] {
                        assert!(
                            state
                                .script_fields()
                                .any(|f| f == (name, vetorim_engine::ScriptValue::Int(value)))
                        );
                    }
                    frame
                };
                if pointer {
                    vetorim_render::exercise_focus_click(70, retry_ms, point, &mut dispatch)
                } else {
                    vetorim_render::exercise_focus_resume(70, retry_ms, &mut dispatch)
                }
                .unwrap();
                assert!(expected.next().is_none());
                studio.update(&click, 1);
                assert_eq!(studio.engine.won(), partial && retry_ms == 0);
                assert_eq!(
                    studio.engine.score(),
                    (usize::from(partial) + usize::from(retry_ms == 0), 2)
                );
                studio.update(&[Input::Key(82)], 0);
            }
        }
    }

    #[test]
    #[cfg(windows)]
    fn windows_paused_focus_restart() {
        let dir = ScratchController(capture_dir());
        let mut studio = combined_preview(&dir);
        let left = Input::Arrow("left".parse().unwrap());
        let click = [
            Input::Down(vetorim_format::Point { x: 700, y: 350 }),
            Input::Up,
        ];
        for partial in [false, true] {
            if partial {
                studio.update(&click, 0);
            }
            let mut expected = [
                Some(Input::Key(70)),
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
            vetorim_render::exercise_focus_cycle(70, |inputs, ms| {
                let (step, event) = expected.next().unwrap();
                assert_eq!(inputs, event.as_slice());
                let frame = studio.update(inputs, ms);
                let state = &studio.engine;
                assert_eq!(studio.paused, step < 5);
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
                    check_daybreak(state, elapsed, 0, 0);
                }
                frame
            })
            .unwrap();
            assert!(expected.next().is_none());
            studio.update(&click, 0);
            assert!(studio.engine.won());
            studio.update(&[Input::Key(82)], 0);
        }
    }

    #[test]
    fn timed_paused_restart() {
        let dir = ScratchController(capture_dir());
        let mut studio = combined_preview(&dir);
        let key = [Input::Arrow("left".parse().unwrap())];
        let click = [
            Input::Down(vetorim_format::Point { x: 700, y: 350 }),
            Input::Up,
        ];
        let pause = [Input::Key(70)];
        let restart = [Input::Key(82)];
        for (pending, other, pending_peak1) in
            [(&key[..], &click[..], true), (&click[..], &key[..], false)]
        {
            for partial in [false, true] {
                for fresh in [false, true] {
                    let before = if partial { other } else { &[] };
                    studio.update(&[before, &pause].concat(), 5999);
                    studio.update(pending, 8000);
                    assert!(studio.paused);
                    let state = &studio.engine;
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
                    studio.update(&[pending, &restart, after].concat(), 9000);
                    for ms in [0, 1] {
                        if ms == 1 {
                            studio.update(&[], 1);
                        }
                        assert!(!studio.paused);
                        let state = &studio.engine;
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
                        check_daybreak(state, ms, 0, 0);
                    }
                    // A new press or click on the suppressed target must still work.
                    studio.update(pending, 0);
                    assert_eq!(studio.engine.score(), (1 + usize::from(fresh), 2));
                    assert_eq!(studio.engine.won(), fresh);
                    assert!(
                        studio
                            .engine
                            .active_position(if pending_peak1 { "peak1" } else { "peak3" })
                            .is_none()
                    );
                    studio.update(other, 0);
                    assert!(studio.engine.won());
                    assert_eq!(studio.engine.score(), (2, 2));
                    assert_eq!(studio.engine.remaining_ms(), Some(5999));
                    studio.update(&restart, 0);
                }
            }
        }
    }

    #[test]
    fn timed_interleaved_restart() {
        let dir = ScratchController(capture_dir());
        let mut studio = combined_preview(&dir);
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
                    studio.update(first, delta);
                    let live = delta == 5999;
                    let state = &studio.engine;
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
                    studio.update(&restart, 0);
                    for finish in [5999, 6000] {
                        studio.update(&batch, delta);
                        // A duplicate hit one millisecond later must not expire the new round.
                        for ms in [0, 1] {
                            if ms == 1 {
                                studio.update(second, 1);
                            }
                            assert!(!studio.paused);
                            let state = &studio.engine;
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
                            check_daybreak(state, ms, 0, 0);
                        }
                        let win = finish == 5999;
                        studio.update(other, finish - 1);
                        for repeat in [false, true] {
                            if repeat {
                                studio.update(other, 1);
                            }
                            let state = &studio.engine;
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
                            for (name, value) in [("ticks", 5), ("changes", 1), ("seen", 0)] {
                                assert!(
                                    state
                                        .script_fields()
                                        .any(|f| f
                                            == (name, vetorim_engine::ScriptValue::Int(value)))
                                );
                            }
                        }
                        studio.update(&restart, 0);
                        assert_eq!(studio.engine.score(), (0, 2));
                        assert_eq!(studio.engine.remaining_ms(), Some(6000));
                    }
                }
            }
        }
    }

    #[test]
    fn timed_interleaved_pause() {
        let dir = ScratchController(capture_dir());
        let mut studio = combined_preview(&dir);
        for x in [290, 700] {
            for key_first in [true, false] {
                let key = [Input::Arrow("left".parse().unwrap())];
                let click = [Input::Down(vetorim_format::Point { x, y: 350 }), Input::Up];
                let (first, second) = if key_first {
                    (&key[..], &click[..])
                } else {
                    (&click[..], &key[..])
                };
                let pause = [Input::Key(70)];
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
                        studio.update(inputs, ms);
                        assert_eq!(studio.paused, frozen);
                        let state = &studio.engine;
                        for (name, value) in [("ticks", 5), ("changes", 1), ("seen", 0)] {
                            assert!(
                                state
                                    .script_fields()
                                    .any(|f| f == (name, vetorim_engine::ScriptValue::Int(value)))
                            );
                        }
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
                    studio.update(second, retry_ms);
                    assert_eq!(studio.engine.won(), win);
                    assert_eq!(studio.engine.timed_out(), !live || retry_ms == 1);
                    assert_eq!(studio.engine.remaining_ms(), Some(6000 - delta - retry_ms));
                    assert_eq!(
                        studio.engine.score(),
                        (usize::from(live) + usize::from(win), 2)
                    );
                    // Try both targets again as the last millisecond expires.
                    studio.update(
                        &[
                            key[0],
                            Input::Down(vetorim_format::Point { x: 700, y: 350 }),
                            Input::Up,
                        ],
                        1,
                    );
                    let state = &studio.engine;
                    for (name, value) in [("ticks", 5), ("changes", 1), ("seen", 0)] {
                        assert!(
                            state
                                .script_fields()
                                .any(|f| f == (name, vetorim_engine::ScriptValue::Int(value)))
                        );
                    }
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

                    studio.update(&[Input::Key(82)], 0);
                    assert!(!studio.paused);
                    assert_eq!(studio.engine.score(), (0, 2));
                    assert_eq!(studio.engine.remaining_ms(), Some(6000));
                }
            }
        }
    }

    #[test]
    fn timed_paused_collection() {
        let dir = ScratchController(capture_dir());
        let mut studio = combined_preview(&dir);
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
                        inputs.insert(0, Input::Key(70));
                    }
                    inputs
                };
                // A resume alone must not replay either suppressed input.
                studio.update(&batch(true), 5999);
                studio.update(&[Input::Key(70)], 8000);
                assert!(!studio.paused);
                assert_eq!(studio.engine.score(), (0, 2));
                assert_eq!(studio.engine.remaining_ms(), Some(1));
                studio.update(&[Input::Key(82)], 0);
                let win = x == 700;
                // Pause before both inputs, hold, then resume before both.
                for (delta, toggle, frozen) in
                    [(5999, true, true), (8000, false, true), (9000, true, false)]
                {
                    studio.update(&batch(toggle), delta);
                    assert_eq!(studio.paused, frozen);
                    assert_eq!(studio.engine.elapsed_ms(), 5999);
                    assert_eq!(studio.engine.remaining_ms(), Some(1));
                    assert!(!studio.engine.timed_out());
                    assert_eq!(studio.engine.won(), !frozen && win);
                    let expected = if frozen {
                        0
                    } else if win {
                        2
                    } else {
                        1
                    };
                    assert_eq!(studio.engine.score(), (expected, 2));
                    assert_eq!(studio.engine.active_position("peak1").is_some(), frozen);
                    assert_eq!(
                        studio.engine.active_position("peak3").is_some(),
                        frozen || !win
                    );
                    for (name, value) in [("ticks", 5), ("changes", 1), ("seen", 0)] {
                        assert!(
                            studio
                                .engine
                                .script_fields()
                                .any(|f| f == (name, vetorim_engine::ScriptValue::Int(value)))
                        );
                    }
                }
                studio.update(
                    &[
                        Input::Arrow("left".parse().unwrap()),
                        Input::Down(vetorim_format::Point { x: 700, y: 350 }),
                        Input::Up,
                    ],
                    1,
                );
                assert_eq!(studio.engine.timed_out(), !win);
                assert_eq!(studio.engine.won(), win);
                assert_eq!(studio.engine.remaining_ms(), Some(u64::from(win)));
                assert_eq!(studio.engine.score(), (if win { 2 } else { 1 }, 2));
                studio.update(&[Input::Key(82)], 0);
                assert!(!studio.paused);
                assert_eq!(studio.engine.score(), (0, 2));
                assert_eq!(studio.engine.remaining_ms(), Some(6000));
            }
        }
    }

    fn combined_preview(dir: &ScratchController) -> Studio {
        let path = dir.0.join("controller.vts");
        let text = long_daybreak()
            .replace("public var peak1:", "public var peak3:Sprite; public var peak1:")
            .replace("sun.addEventListener", "peak1.bindKey(Keyboard.LEFT); peak3.addEventListener(MouseEvent.CLICK, other); sun.addEventListener")
            .replace("private function rise", "private function other(event:MouseEvent):void { peak3.collect(); } private function rise");
        std::fs::write(&path, text).unwrap();
        let mut studio = flight().with_controller(&path).unwrap();
        studio.source.time_limit_ms = Some(6000);
        studio.update(&[Input::Key(32)], 0);
        studio
    }

    #[test]
    fn timed_combined_collection() {
        use vetorim_engine::ScriptValue;
        let dir = ScratchController(capture_dir());
        let mut studio = combined_preview(&dir);
        // Either input alone must reach Peak 1, or one could mask a missed hit.
        for single in [
            vec![Input::Arrow(crate::Arrow::Left)],
            vec![Input::Down(Point { x: 290, y: 350 }), Input::Up],
        ] {
            studio.update(&single, 5999);
            assert_eq!(studio.engine.score(), (1, 2));
            assert!(studio.engine.active_position("peak1").is_none());
            assert!(studio.engine.active_position("peak3").is_some());
            studio.update(&[Input::Key(82)], 0);
        }
        for (x, shared) in [(290, true), (700, false)] {
            for key_first in [true, false] {
                let key = Input::Arrow(crate::Arrow::Left);
                let down = Input::Down(Point { x, y: 350 });
                let batch = if key_first {
                    [key, down, Input::Up]
                } else {
                    [down, Input::Up, key]
                };
                for delta in [5999, 6000] {
                    let early = delta == 5999;
                    let win = early && !shared;
                    let score = usize::from(early) + usize::from(win);
                    studio.update(&batch, delta);
                    for repeat in [false, true] {
                        if repeat {
                            // Try to complete a partial score exactly at expiry.
                            studio.update(
                                &[
                                    Input::Arrow(crate::Arrow::Left),
                                    Input::Down(Point { x: 700, y: 350 }),
                                    Input::Up,
                                ],
                                1,
                            );
                        }
                        let engine = &studio.engine;
                        let expired = !early || (repeat && !win);
                        assert_eq!(engine.elapsed_ms(), if expired { 6000 } else { 5999 });
                        assert_eq!(engine.remaining_ms(), Some(u64::from(!expired)));
                        assert_eq!(engine.timed_out(), expired);
                        assert_eq!(engine.won(), win);
                        assert_eq!(
                            engine.score(),
                            (score, 2),
                            "x={x}, key first={key_first}, delta={delta}"
                        );
                        assert_eq!(engine.active_position("peak1").is_none(), early);
                        assert_eq!(engine.active_position("peak3").is_none(), win);
                        for (name, value) in [("ticks", 5), ("changes", 1), ("seen", 0)] {
                            assert!(
                                engine
                                    .script_fields()
                                    .any(|field| field == (name, ScriptValue::Int(value)))
                            );
                        }
                    }
                    studio.update(&[Input::Key(82)], 0);
                    let engine = &studio.engine;
                    assert_eq!(engine.score(), (0, 2));
                    assert_eq!(engine.remaining_ms(), Some(6000));
                    assert!(engine.active_position("peak1").is_some());
                    assert!(engine.active_position("peak3").is_some());
                    check_daybreak(engine, 0, 0, 0);
                }
            }
        }
    }

    #[test]
    fn timed_collection_beyond_periodic_limit() {
        use vetorim_engine::ScriptValue;
        let dir = ScratchController(capture_dir());
        let path = dir.0.join("controller.vts");
        std::fs::write(&path, long_daybreak()).unwrap();
        let click = [Input::Down(Point { x: 290, y: 350 }), Input::Up];
        for limit in [6000_u32, 6001] {
            let mut studio = flight().with_controller(&path).unwrap();
            studio.source.time_limit_ms = Some(limit);
            studio.update(&[Input::Key(32)], 0);
            let deadline = u64::from(limit);
            for delta in [deadline - 1, deadline, 10000] {
                let win = delta < deadline;
                let changes = if limit == 6001 { 2 } else { 1 };
                // Winning freezes time, so eligible cues must run before the click.
                for ms in [delta, 1000] {
                    studio.update(&click, ms);
                    let engine = &studio.engine;
                    assert!(studio.preview && engine.finished());
                    assert_eq!(engine.elapsed_ms(), delta.min(deadline));
                    assert_eq!(engine.remaining_ms(), Some(u64::from(win)));
                    assert_eq!(engine.won(), win);
                    assert_eq!(engine.timed_out(), !win);
                    assert_eq!(engine.score(), (usize::from(win), 1));
                    assert_eq!(engine.active_position("peak1").is_none(), win);
                    for (name, value) in [
                        ("ticks", 5),
                        ("changes", changes),
                        ("seen", if limit == 6001 { 2 } else { 0 }),
                    ] {
                        assert!(
                            engine
                                .script_fields()
                                .any(|field| field == (name, ScriptValue::Int(value))),
                            "{name} at {delta} ms with deadline {limit}"
                        );
                    }
                }
                studio.update(&[Input::Key(82)], 0);
                let engine = &studio.engine;
                assert!(!engine.finished() && engine.active_position("peak1").is_some());
                assert_eq!(engine.score(), (0, 1));
                assert_eq!(engine.remaining_ms(), Some(deadline));
                check_daybreak(engine, 0, 0, 0);
            }
        }
    }

    #[test]
    fn timed_completion_beyond_periodic_limit() {
        use vetorim_engine::ScriptValue;
        let dir = ScratchController(capture_dir());
        let path = dir.0.join("controller.vts");
        let text = long_daybreak();
        std::fs::write(&path, &text).unwrap();
        for limit in [5999, 6000, 6001] {
            let mut studio = flight().with_controller(&path).unwrap();
            studio.source.time_limit_ms = Some(limit);
            studio.update(&[Input::Key(32)], 0);
            for (first, last) in [(0, u64::from(limit)), (0, 10000), (5000, 5000)] {
                assert!(studio.preview && !studio.engine.finished());
                assert_eq!(studio.engine.remaining_ms(), Some(limit.into()));
                studio.update(&[], first);
                // Dip at 5800 always runs. Rise precedes Record in scene order
                // at 6000 despite reverse registration. Dusk at 6200 never runs.
                let pair = limit > 6000;
                for ms in [last, 1000] {
                    studio.update(&[], ms);
                    let engine = &studio.engine;
                    assert!(engine.timed_out() && engine.finished());
                    assert_eq!(engine.elapsed_ms(), u64::from(limit));
                    assert_eq!(engine.remaining_ms(), Some(0));
                    assert_eq!(engine.score(), (0, 1));
                    for (name, value) in [
                        ("changes", if pair { 2 } else { 1 }),
                        ("seen", if pair { 2 } else { 0 }),
                        ("ticks", if first > 0 && pair { 6 } else { 5 }),
                    ] {
                        assert!(
                            engine
                                .script_fields()
                                .any(|field| field == (name, ScriptValue::Int(value))),
                            "{name} at {limit} ms after {first}+{last}"
                        );
                    }
                    assert_eq!(
                        engine.active_position("sun"),
                        Some(Point {
                            x: if pair { 575 } else { 675 },
                            y: 135
                        })
                    );
                }
                studio.update(&[Input::Key(82)], 0);
                check_daybreak(&studio.engine, 0, 0, 0);
            }
        }
    }

    #[test]
    fn timed_reload_at_deadline() {
        // Only the linked controller supplies a collectible. Build the timed
        // preview in memory as in the frame label tests.
        let dir = ScratchController(capture_dir());
        let path = dir.0.join("controller.vts");
        let text = collectible_daybreak();
        std::fs::write(&path, &text).unwrap();
        let mut studio = flight().with_controller(&path).unwrap();
        studio.source.time_limit_ms = Some(1000);
        studio.update(&[Input::Key(32)], 0);
        assert!(studio.preview && studio.engine.advance_before_input());
        studio.update(&[], 999);
        assert_eq!(studio.engine.remaining_ms(), Some(1));
        std::fs::write(&path, "invalid script").unwrap();
        for ms in [1, 5000] {
            studio.message.clear();
            let frame = studio.update(&[Input::Key(116), Input::Key(82), Input::Key(32)], ms);
            assert!(
                frame.status.contains("Reload failed: 1:1"),
                "{}",
                frame.status
            );
            assert!(studio.preview && studio.engine.timed_out());
            assert_eq!(studio.engine.remaining_ms(), Some(0));
            // The deadline wins over callbacks scheduled at the same instant.
            check_daybreak(&studio.engine, 1000, 0, 0);
            assert_eq!(studio.controller.as_deref(), Some(text.as_str()));
        }
        std::fs::write(&path, &text).unwrap();
        studio.update(&[Input::Key(116)], 100);
        assert!(studio.preview && !studio.paused && !studio.engine.finished());
        assert_eq!(studio.engine.remaining_ms(), Some(1000));
        check_daybreak(&studio.engine, 0, 0, 0);
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "shows non-activating Windows Studio workspaces"]
    fn windows_timed_reload() {
        use vetorim_render::WorkspaceStep::{Key, Playback};
        let dir = ScratchController(capture_dir());
        let path = dir.0.join("controller.vts");
        let old = include_str!("../../../examples/daybreak.vts");
        let new = include_str!("../../../examples/sun-clock.vts");
        let broken = old.replace("badge", "missingBadge");
        let key = |code| Key {
            code,
            ctrl: false,
            shift: false,
        };
        let pause = (Playback("Pause or resume preview\tF"), Input::Key(70));
        let restart = (key(82), Input::Key(82));
        let leave = (Playback("Preview or edit\tSpace"), Input::Key(32));
        for reload in [key(116), Playback("Reload controller and play\tF5")] {
            std::fs::write(&path, old).unwrap();
            let mut studio = flight().with_controller(&path).unwrap();
            studio.selected = Some(0);
            studio.update(
                &[Input::Key(67), Input::Key(67), Input::Undo, Input::Key(32)],
                0,
            );
            assert!(studio.preview && studio.engine.advance_before_input());
            let source = studio.source.clone();
            let saved = studio.saved.clone();
            let undo = studio.undo.clone();
            let redo = studio.redo.clone();
            let attachment = studio.controller_path.clone();
            assert_eq!((undo.len(), redo.len()), (1, 1));
            let accepted = studio.compile_for_playback().unwrap();
            let mut reference = Engine::new(accepted.clone()).unwrap();
            // Leading command, interval, expected clock, pause, cue count, timer count.
            let cases = [
                (None, 999, 999, false, 0, 0),
                (Some(pause), 1, 1000, true, 1, 1),
                (None, 5000, 1000, true, 1, 1),
                (Some(pause), 5000, 1000, false, 1, 1),
                (None, 1000, 2000, false, 1, 2),
                (None, 4000, 6000, false, 2, 6),
                (Some(restart), 5000, 0, false, 0, 0),
            ];
            let mut batches: Vec<_> = cases
                .iter()
                .map(|row| {
                    let mut batch = Vec::new();
                    if let Some(first) = row.0 {
                        batch.push(first.0);
                    }
                    batch.extend([reload, restart.0, leave.0]);
                    batch
                })
                .collect();
            batches.push(vec![reload, leave.0]);
            let mut delivered = 0;
            vetorim_render::exercise_workspace(menus::STUDIO, batches, |inputs| {
                let case = cases.get(delivered);
                delivered += 1;
                studio.message.clear();
                let frame = if let Some(&(first, interval, ms, paused, changes, ticks)) = case {
                    let mut events = Vec::new();
                    if let Some((_, event)) = first {
                        events.push(event);
                    }
                    events.extend([Input::Key(116), restart.1, leave.1]);
                    assert_eq!(inputs, events);
                    let (text, error) = if delivered % 2 == 1 {
                        ("invalid script", "1:1")
                    } else {
                        (broken.as_str(), "unknown scene object missingBadge")
                    };
                    std::fs::write(&path, text).unwrap();
                    let frame = studio.update(inputs, interval);
                    assert!(
                        studio.message.starts_with("Reload failed:")
                            && studio.message.contains(error),
                        "{}",
                        studio.message
                    );
                    assert!(frame.status.contains(&studio.message));
                    assert_eq!(studio.paused, paused);
                    assert_eq!(studio.controller.as_deref(), Some(old));
                    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
                    assert!(studio.compile_for_playback().unwrap() == accepted);
                    check_daybreak(&studio.engine, ms, changes, ticks);
                    // Keep the control below the per-update timer catch-up cap.
                    if ms < reference.elapsed_ms() {
                        reference.restart();
                    }
                    reference.advance(ms - reference.elapsed_ms());
                    check_daybreak(&reference, ms, changes, ticks);
                    assert!(frame.figures == reference.frame());
                    frame
                } else {
                    assert_eq!(inputs, &[Input::Key(116), leave.1]);
                    std::fs::write(&path, new).unwrap();
                    let frame = studio.update(inputs, 1000);
                    assert!(studio.message.is_empty() && !studio.paused);
                    assert_eq!(studio.controller.as_deref(), Some(new));
                    assert_eq!(studio.engine.elapsed_ms(), 0);
                    assert!(studio.compile_for_playback().unwrap() != accepted);
                    frame
                };
                assert!(studio.preview && frame.dirty && frame.selected.is_none());
                assert_eq!(studio.selected, Some(0));
                assert_eq!(studio.controller_path, attachment);
                assert!(studio.source == source && studio.saved == saved);
                assert!(studio.undo == undo && studio.redo == redo);
                (frame, studio.preview_timeline(), menus::workspace(&studio))
            })
            .unwrap();
            assert_eq!(delivered, cases.len() + 1);
            studio.update(&[], 60);
            assert_eq!(
                studio.engine.active_position("sun"),
                Some(Point { x: 672, y: 45 })
            );
        }
        let scratch = dir.0.clone();
        drop(dir);
        assert!(!scratch.exists());
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "shows non-activating Windows Studio workspaces"]
    fn windows_active_reload() {
        use vetorim_engine::ScriptValue;
        use vetorim_render::WorkspaceStep::{Key, Playback};

        let dir = ScratchController(capture_dir());
        let path = dir.0.join("controller.vts");
        let old = include_str!("../../../examples/clearance.vts");
        let new = include_str!("../../../examples/flight.vts");
        let broken = old.replace("basket", "missingBasket");
        let oversized = vec![b' '; 65537];
        let key = |code| Key {
            code,
            ctrl: false,
            shift: false,
        };
        let f5 = (key(116), Input::Key(116));
        let menu = (Playback("Reload controller and play\tF5"), Input::Key(116));
        let pause = (Playback("Pause or resume preview\tF"), Input::Key(70));
        let restart = (key(82), Input::Key(82));
        let leave = (Playback("Preview or edit\tSpace"), Input::Key(32));
        let signal = [Input::Down(Point { x: 740, y: 110 }), Input::Up];
        for reload in [f5, menu] {
            for paused in [false, true] {
                std::fs::write(&path, old).unwrap();
                let mut studio = flight().with_controller(&path).unwrap();
                let saved = studio.saved.clone();
                let attached = studio.controller_path.clone();
                studio.selected = Some(0);
                studio.update(
                    &[Input::Key(67), Input::Key(67), Input::Undo, Input::Key(32)],
                    0,
                );
                let source = studio.source.clone();
                let undo = studio.undo.clone();
                let redo = studio.redo.clone();
                assert_eq!((undo.len(), redo.len()), (1, 1));
                let accepted = studio.compile_for_playback().unwrap();
                studio.update(&signal, 800);
                if paused {
                    studio.update(&[Input::Key(70)], 0);
                }
                let live = studio.engine.frame();
                let check_editor = |s: &Studio| {
                    assert!(s.preview && s.source == source && s.saved == saved);
                    assert_eq!(s.selected, Some(0));
                    assert_eq!(s.controller_path, attached);
                    assert!(s.undo == undo && s.redo == redo);
                };
                // The second and third batches change pause state before reload.
                let cases: [(&[u8], &str, bool); 3] = [
                    (b"invalid script", "1:1", paused),
                    (
                        broken.as_bytes(),
                        "unknown scene object missingBasket",
                        !paused,
                    ),
                    (&oversized, "Script exceeds 65536 bytes", paused),
                ];
                let batches = [
                    vec![reload, restart, leave],
                    vec![pause, reload, restart, leave],
                    vec![pause, reload, restart, leave],
                ];
                let steps = batches
                    .iter()
                    .map(|row| row.iter().map(|p| p.0).collect())
                    .collect();
                let mut expected = batches.into_iter().zip(cases);
                vetorim_render::exercise_workspace(menus::STUDIO, steps, |inputs| {
                    let (row, (bytes, reason, should_pause)) = expected.next().unwrap();
                    assert_eq!(inputs, row.iter().map(|p| p.1).collect::<Vec<_>>());
                    std::fs::write(&path, bytes).unwrap();
                    let frame = studio.update(inputs, 5000);
                    assert!(
                        studio.message.starts_with("Reload failed:")
                            && studio.message.contains(reason),
                        "{}",
                        studio.message
                    );
                    assert!(frame.status.contains(&studio.message));
                    assert_eq!(frame.status.contains("PAUSED"), should_pause);
                    assert!(frame.dirty && frame.selected.is_none());
                    check_editor(&studio);
                    assert_eq!(studio.paused, should_pause);
                    assert_eq!(studio.engine.elapsed_ms(), 800);
                    assert!(frame.figures == live);
                    assert_eq!(
                        studio.engine.script_fields().collect::<Vec<_>>(),
                        [("cleared", ScriptValue::Boolean(true))]
                    );
                    assert_eq!(studio.controller.as_deref(), Some(old));
                    assert!(studio.compile_for_playback().unwrap() == accepted);
                    assert_eq!(std::fs::read(&path).unwrap(), bytes);
                    (frame, studio.preview_timeline(), menus::workspace(&studio))
                })
                .unwrap();
                assert!(expected.next().is_none());
                // Exercise the accepted VM while the disk copy is still invalid.
                if paused {
                    studio.update(&[Input::Key(70)], 0);
                }
                studio.update(&signal, 200);
                assert_eq!(
                    studio.engine.script_fields().next(),
                    Some(("cleared", ScriptValue::Boolean(false)))
                );
                assert_eq!(studio.engine.elapsed_ms(), 1000);
                assert!(studio.engine.frame() != live);
                if paused {
                    studio.update(&[Input::Key(70)], 0);
                }
                std::fs::write(&path, new).unwrap();
                let mut delivered = false;
                vetorim_render::exercise_workspace(
                    menus::STUDIO,
                    vec![vec![reload.0, restart.0, leave.0]],
                    |inputs| {
                        assert!(!delivered);
                        delivered = true;
                        assert_eq!(inputs, &[reload.1, restart.1, leave.1]);
                        let frame = studio.update(inputs, 5000);
                        check_editor(&studio);
                        assert!(!studio.paused && studio.message.is_empty());
                        assert_eq!(studio.engine.elapsed_ms(), 0);
                        assert_eq!(studio.controller.as_deref(), Some(new));
                        assert!(studio.engine.script_fields().next().is_none());
                        assert!(studio.compile_for_playback().unwrap() != accepted);
                        (frame, studio.preview_timeline(), menus::workspace(&studio))
                    },
                )
                .unwrap();
                assert!(delivered);
                studio.update(&[Input::Down(Point { x: 185, y: 173 }), Input::Up], 800);
                assert_eq!(
                    studio.engine.active_position("badge"),
                    Some(Point { x: 174, y: 304 })
                );
                assert_eq!(
                    studio.engine.active_position("envelope"),
                    Some(Point { x: 100, y: 82 })
                );
                check_editor(&studio);
            }
        }
        let scratch = dir.0.clone();
        drop(dir);
        assert!(!scratch.exists());
    }

    #[test]
    fn align_stage_history_and_preview() {
        let mut source = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        source.objects[1].parent = Some("ball".into());
        let mut s = Studio::new(source.clone()).unwrap();
        let right = Input::AlignStage(Arrow::Right);
        assert!(s.handle(&right).is_err());
        s.update(&[Input::Key(9), right], 0);
        assert_eq!(s.engine.world_pos(1), Some(Point { x: 800, y: 630 }));
        assert_eq!(s.source.objects[1].pos, Point { x: 620, y: 410 });
        assert_eq!(s.selected, Some(1));
        let edited = s.source.clone();
        s.update(&[right, Input::Undo], 0);
        assert!(s.source == source);
        s.update(&[Input::Key(32), right, Input::Key(32)], 0);
        assert!(s.source == source && !s.preview);
        s.handle(&Input::Redo).unwrap();
        assert!(s.source == edited);
        s.update(&[Input::Key(9), Input::AlignStage(Arrow::Up)], 0);
        assert_eq!(s.engine.world_pos(1), Some(Point { x: 800, y: 410 }));
        assert!(s.source.objects[0].motion == source.objects[0].motion);
    }
    #[test]
    fn align_stage_rejects_cancelled_ancestor_scales() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        let mut leaf = scene.objects[1].clone();
        leaf.id = "leaf".into();
        leaf.parent = Some("resetButton".into());
        scene.objects.push(leaf);
        scene.objects[1].parent = Some("ball".into());
        for (object, scale) in scene.objects.iter_mut().zip([200, 50]) {
            object.scale_x_percent = scale;
            object.scale_y_percent = scale;
        }
        let mut s = Studio::new(scene.clone()).unwrap();
        s.update(&[Input::Key(9), Input::Key(68), Input::Undo], 0);
        assert_eq!(s.selected, Some(2));
        assert!(s.handle(&Input::AlignStage(Arrow::Left)).is_err());
        assert!(s.source == scene && s.undo.is_empty() && s.redo.len() == 1);
        assert_eq!(s.selected, Some(2));
    }
    #[test]
    fn align_stage_rejects_unsafe_placement() {
        let mut source = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        source.objects[0].pos.x = -10000;
        source.objects[1].parent = Some("ball".into());
        let mut s = Studio::new(source.clone()).unwrap();
        s.update(
            &[Input::Key(9), Input::AlignStage(Arrow::Up), Input::Undo],
            0,
        );
        assert!(s.handle(&Input::AlignStage(Arrow::Right)).is_err());
        assert!(s.source == source && s.undo.is_empty());
        s.handle(&Input::Redo).unwrap();
        assert_eq!(s.engine.world_pos(1).unwrap().y, 0);
        s.set_transform(45, 100, 100).unwrap();
        let before = s.source.clone();
        assert!(s.handle(&Input::AlignStage(Arrow::Down)).is_err());
        assert!(s.source == before);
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
    fn toolbar_layer_tree() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/starlock.json")).unwrap())
                .unwrap();
        let before = s.source.clone();
        let mut seen = Vec::new();
        let mut pages = 0;
        loop {
            let page = menus::workspace(&s).layers.unwrap();
            assert_eq!(page.page, pages);
            assert_eq!(page.count, 39);
            assert_eq!(page.previous.is_none(), pages == 0);
            for row in page.rows {
                assert!(!seen.contains(&row.index));
                let object = &s.source.objects[row.index];
                assert_eq!(object.id, row.id);
                if let Some(parent) = &object.parent {
                    assert!(
                        seen.iter()
                            .any(|&i: &usize| s.source.objects[i].id == *parent)
                    );
                    assert!(row.depth > 0);
                } else {
                    assert_eq!(row.depth, 0);
                }
                seen.push(row.index);
                s.update(&[Input::SelectLayer(row.index)], 0);
                let ui = menus::workspace(&s);
                assert_eq!(ui.properties.unwrap().id, row.id);
                assert_eq!(
                    ui.layers
                        .unwrap()
                        .rows
                        .iter()
                        .filter(|r| r.selected)
                        .count(),
                    1
                );
            }
            pages += 1;
            if let Some(next) = page.next {
                s.update(&[Input::SelectLayer(next)], 0);
            } else {
                break;
            }
        }
        assert_eq!(seen.len(), 232);
        for parent in [None, Some("ship")] {
            let siblings: Vec<_> = seen
                .iter()
                .copied()
                .filter(|&i| s.source.objects[i].parent.as_deref() == parent)
                .collect();
            assert!(siblings.windows(2).all(|pair| pair[0] > pair[1]));
        }
        assert_eq!(menus::workspace(&s).layers.unwrap().rows.len(), 4);
        while let Some(prev) = menus::workspace(&s).layers.unwrap().previous {
            s.update(&[Input::SelectLayer(prev)], 0);
            pages -= 1;
        }
        assert_eq!(pages, 1);
        assert!(s.source == before && s.undo.is_empty());
        let selected = s.selected;
        s.update(&[Input::Key(32), Input::SelectLayer(0)], 0);
        assert!(menus::workspace(&s).layers.is_none() && s.selected == selected);
        let mut scene = before;
        scene.objects.reverse();
        let mut s = Studio::new(scene).unwrap();
        let cockpit = s
            .source
            .objects
            .iter()
            .position(|o| o.id == "cockpit")
            .unwrap();
        let ship = s
            .source
            .objects
            .iter()
            .position(|o| o.id == "ship")
            .unwrap();
        assert!(ship > cockpit);
        let depth = |s: &Studio| {
            menus::workspace(s)
                .layers
                .unwrap()
                .rows
                .into_iter()
                .find(|r| r.selected)
                .unwrap()
                .depth
        };
        s.update(&[Input::SelectLayer(cockpit)], 0);
        assert_eq!(depth(&s), 1);
        s.update(&[Input::Key(85)], 0);
        assert_eq!(depth(&s), 0);
        s.update(&[Input::Undo], 0);
        assert_eq!(depth(&s), 1);
    }
    #[test]
    fn toolbar_properties_roundtrip() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/starlock.json")).unwrap())
                .unwrap();
        assert!(menus::workspace(&s).properties.is_none());
        let i = s
            .source
            .objects
            .iter()
            .position(|o| o.id == "cockpit")
            .unwrap();
        s.select_layer(i).unwrap();
        let before = s.source.clone();
        let panel = menus::workspace(&s).properties.unwrap();
        assert_eq!(panel.position, Point { x: 18, y: -20 });
        assert_eq!(panel.parent.as_deref(), Some("ship"));
        assert_eq!(panel.shape, "Ellipse");
        assert_eq!(panel.actions[9], Input::Key(113));
        s.picker = |rgb| {
            assert_eq!(rgb, 0x86fff0);
            Ok(Some(0x123456))
        };
        for n in [1, 2, 5, 6, 8] {
            s.update(&[panel.actions[n]], 0);
        }
        let edited = menus::workspace(&s).properties.unwrap();
        assert_eq!(edited.position, Point { x: 19, y: -21 });
        assert_eq!(edited.size, Point { x: 58, y: 30 });
        assert_eq!(edited.color, 0x123456);
        assert_eq!(s.engine.world_pos(i), Some(Point { x: 82, y: 383 }));
        assert!(s.source.objects[i].motion == before.objects[i].motion);
        s.rename_with(|_| Ok(Some("canopy".into()))).unwrap();
        assert_eq!(menus::workspace(&s).properties.unwrap().id, "canopy");
        let final_scene = s.source.clone();
        assert_eq!(s.undo.len(), 6);
        s.update(&[Input::Undo; 6], 0);
        assert!(s.source == before);
        s.update(&[Input::Redo; 6], 0);
        assert!(s.source == final_scene);
        let dir = capture_dir();
        let path = dir.join("edited.json");
        s.source.save_new(&path).unwrap();
        assert!(Scene::read(path).unwrap() == final_scene);
        std::fs::remove_dir_all(dir).unwrap();
        s.update(&[Input::Key(32)], 0);
        assert!(menus::workspace(&s).properties.is_none());
        s.update(&[Input::Key(32), Input::Key(9)], 0);
        assert_ne!(menus::workspace(&s).properties.unwrap().id, "canopy");
    }
    #[test]
    fn toolbar_stage_history() {
        let a = Point { x: 450, y: 100 };
        let b = Point { x: 480, y: 125 };
        for gesture in [
            [Input::Down(a), Input::Drag(b), Input::Up],
            [Input::Target(a), Input::TargetDrag(b), Input::Up],
        ] {
            let mut s = demo();
            s.update(&[Input::Down(a), Input::Up], 0);
            let original = s.source.clone();
            s.update(&gesture, 0);
            assert_eq!(s.undo.len(), 1);
            assert!(s.source != original);
            s.update(&[Input::Undo], 0);
            assert!(s.source == original);
        }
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
    fn navigate_relatives_without_editing() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        let mut child = scene.objects[1].clone();
        child.id = "front".into();
        child.parent = Some("ball".into());
        child.pos.x = 1200;
        scene.objects[1].parent = child.parent.clone();
        let mut other = child.clone();
        other.id = "other".into();
        other.parent = None;
        scene.objects.swap(0, 1);
        scene.objects.insert(1, other);
        scene.objects.push(child);
        let mut s = Studio::new(scene.clone()).unwrap();
        let [parent, child, sibling] = [80, 67, 78].map(Input::ShiftKey);
        for event in [parent, child, sibling] {
            assert!(s.handle(&event).is_err());
        }
        s.select_layer(2).unwrap();
        s.handle(&Input::ShiftKey(37)).unwrap();
        s.handle(&Input::Undo).unwrap();
        s.active_stop = Some(0);
        assert!(s.handle(&parent).is_err());
        assert_eq!(s.active_stop, Some(0));
        s.handle(&Input::Key(80)).unwrap();
        s.handle(&child).unwrap();
        assert!(s.message.contains("Offstage") && s.message.contains("front"));
        assert!(!s.choosing_parent && s.active_stop.is_none());
        assert!(s.handle(&child).is_err());
        assert_eq!(s.selected, Some(3));
        for (event, index) in [
            (sibling, 0),
            (sibling, 3),
            (parent, 2),
            (sibling, 1),
            (sibling, 2),
        ] {
            s.handle(&event).unwrap();
            assert_eq!(s.selected, Some(index));
        }
        assert!(!s.update(&[Input::Key(32), child, sibling, parent], 0).dirty);
        assert!(s.preview && s.selected == Some(2) && s.source == scene && s.undo.is_empty());
        s.update(&[Input::Key(32), Input::Redo], 0);
        assert_eq!(s.source.objects[2].pos.x, 179);
    }
    #[test]
    fn only_child_has_no_sibling() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        scene.objects[1].parent = Some("ball".into());
        let mut s = Studio::new(scene).unwrap();
        for i in 0..2 {
            s.select_layer(i).unwrap();
            assert!(s.handle(&Input::ShiftKey(78)).is_err());
            assert_eq!(s.selected, Some(i));
        }
    }
    #[test]
    fn duplicated_collectible_has_its_own_score() {
        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        for event in [
            Input::Key(49),
            Input::Key(71),
            Input::ShiftKey(68),
            Input::Key(32),
        ] {
            s.handle(&event).unwrap();
        }
        let p = Point { x: 450, y: 270 };
        assert_eq!(s.engine.score(), (0, 2));
        s.engine.click(p);
        assert_eq!(s.engine.score(), (1, 2));
        assert_eq!(s.engine.pick(p), Some(0));
        s.engine.click(p);
        assert!(s.engine.won());
    }
    #[test]
    fn stack_tree_in_paint_order() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        let mut child = scene.objects[1].clone();
        child.id = "child".into();
        child.parent = Some("ball".into());
        child.pos = Point { x: 0, y: 0 };
        let mut leaf = child.clone();
        leaf.id = "leaf".into();
        leaf.parent = Some("child".into());
        scene.objects[0].key = Some(Arrow::Right);
        scene.objects[1].pos = scene.objects[0].pos;
        let mut outside = scene.objects[1].clone();
        outside.id = "outside".into();
        scene.objects.insert(0, leaf);
        scene.objects.insert(1, outside);
        scene.objects.insert(2, child);
        let mut s = Studio::new(scene.clone()).unwrap();
        let front = Input::ShiftKey(33);
        let back = Input::ShiftKey(34);
        let hit = Point { x: 230, y: 240 };
        assert!(s.handle(&front).is_err());
        s.selected = Some(3);
        assert_eq!(s.engine.pick(hit), Some(4));
        let check = |s: &Studio, order: [usize; 5]| {
            for (i, original) in order.into_iter().enumerate() {
                assert!(s.source.objects[i] == scene.objects[original]);
                assert_eq!(s.engine.world_pos(i), Some(Point { x: 180, y: 220 }));
            }
            assert_eq!(s.source.objects[s.selected.unwrap()].id, "ball");
        };
        s.handle(&front).unwrap();
        check(&s, [1, 4, 0, 2, 3]);
        assert_eq!(s.engine.pick(hit), Some(4));
        s.handle(&front).unwrap();
        assert_eq!(s.undo.len(), 1);
        s.handle(&back).unwrap();
        check(&s, [0, 2, 3, 1, 4]);
        s.handle(&Input::Undo).unwrap();
        check(&s, [1, 4, 0, 2, 3]);
        s.handle(&front).unwrap();
        s.handle(&Input::Redo).unwrap();
        check(&s, [0, 2, 3, 1, 4]);
        assert_eq!(s.engine.pick(hit), Some(4));
        s.handle(&Input::Undo).unwrap();
        s.handle(&Input::Undo).unwrap();
        check(&s, [0, 1, 2, 3, 4]);
        s.update(&[Input::Key(32), front, back], 0);
        assert!(s.source == scene && s.undo.is_empty());
    }
    #[test]
    fn duplicate_tree_in_paint_order() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        let mut outside = scene.objects[0].clone();
        outside.id = "copy1_ball".into();
        scene.objects[0].parent = Some(outside.id.clone());
        scene.objects[0].key = Some(Arrow::Right);
        scene.objects[1].parent = Some("ball".into());
        scene.objects[1].on_click = Some(" reset  ball ; play copy1_ball".into());
        let mut leaf = scene.objects[1].clone();
        leaf.id = "leaf".into();
        leaf.parent = Some("resetButton".into());
        scene.objects.insert(0, leaf);
        scene.objects.insert(1, outside);
        let mut s = Studio::new(scene.clone()).unwrap();
        assert!(s.handle(&Input::ShiftKey(68)).is_err());
        s.selected = Some(2);
        s.handle(&Input::ShiftKey(68)).unwrap();
        let cloned = s.source.clone();
        let o = &cloned.objects;
        assert!(o[..4] == scene.objects);
        assert_eq!(o.len(), 7);
        assert_eq!(s.selected, Some(5));
        assert_eq!(o[4].parent.as_deref(), Some("copy2_resetButton"));
        assert_eq!(o[4].pos, o[0].pos);
        assert_eq!(o[5].parent, o[2].parent);
        assert_eq!(o[5].pos, Point { x: 196, y: 204 });
        assert_eq!(s.engine.world_pos(5), Some(Point { x: 376, y: 424 }));
        assert!(o[5].motion == o[2].motion && o[5].key.is_none());
        assert_eq!(o[5].on_click.as_deref(), Some("toggle copy2_ball"));
        assert_eq!(o[6].parent.as_deref(), Some("copy2_ball"));
        assert_eq!(
            o[6].on_click.as_deref(),
            Some(" reset  copy2_ball ; play copy1_ball")
        );
        s.handle(&Input::Undo).unwrap();
        assert!(s.source == scene && s.selected == Some(2));
        for bad in ["copy1_", "bad-", &"a".repeat(64)] {
            assert!(s.duplicate_tree(Some(bad)).is_err());
            assert!(s.source == scene && s.undo.is_empty() && s.selected == Some(2));
        }
        s.handle(&Input::Redo).unwrap();
        assert!(s.source == cloned && s.selected == Some(5));
        s.update(&[Input::Key(32), Input::ShiftKey(68)], 0);
        assert!(s.preview && s.source == cloned);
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
        assert!(a.handle(&Input::ShiftKey(68)).is_err());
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
    fn visual_timing_round_trip() {
        let source = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let mut s = Studio::new(source.clone()).unwrap();
        let i = source.objects.iter().position(|o| o.id == "probe").unwrap();
        s.select_layer(i).unwrap();
        let marker = |position| Input::TimeMarker { index: 0, position };
        s.update(&[marker(None)], 0);
        assert_eq!(s.active_stop, Some(0));
        assert!(s.source == source && s.undo.is_empty());
        let frame = s.update(&[marker(Some(375))], 0);
        assert!(frame.status.contains("1800 / 4800 ms"), "{}", frame.status);
        let mut expected = source.clone();
        expected.objects[i].motion.as_mut().unwrap().weights = vec![3, 1, 2, 2];
        assert!(s.source == expected && s.undo.len() == 1);
        s.update(&[Input::Undo], 0);
        assert!(s.source == source);
        s.update(&[Input::Redo], 0);
        assert!(s.source == expected);
        let dir = capture_dir();
        s.draft_dir.clone_from(&dir);
        s.update(&[Input::Key(122)], 0);
        let mut player =
            Engine::new(Scene::read(dir.join("release-1/project.vplay")).unwrap()).unwrap();
        assert!(dir.join("release-1/Web/player.js").is_file());
        let mut bytes = Vec::new();
        s.source.write_to(&mut bytes).unwrap();
        assert!(Scene::parse(&bytes).unwrap() == expected);
        s.update(&[Input::Key(32), marker(Some(200))], 0);
        assert!(s.source == expected && s.undo.len() == 1);
        for (ms, x, y) in [
            (1800, 426, 71),
            (600, 732, 246),
            (1200, 426, 421),
            (1200, 120, 246),
        ] {
            player.advance(ms);
            s.update(&[], ms);
            assert_eq!(player.active_position("probe"), Some(Point { x, y }));
            assert_eq!(
                player.active_position("probe"),
                s.engine.active_position("probe")
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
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
    fn reorder_and_remove_destinations() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let i = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        let m = scene.objects[i].motion.as_mut().unwrap();
        m.weights = vec![1, 2, 3, 4];
        let (a, b, c) = (m.delta, m.waypoints[0], m.waypoints[1]);
        let mut s = Studio::new(scene.clone()).unwrap();
        let [earlier, later, remove] = [74, 76, 8].map(Input::ShiftKey);
        assert!(s.handle(&remove).is_err());
        s.select_layer(i).unwrap();
        assert!(s.handle(&later).is_err());
        s.handle(&Input::Key(74)).unwrap();
        s.handle(&earlier).unwrap();
        assert_eq!(s.active_stop, Some(0));
        let mut wanted = scene.clone();
        let m = wanted.objects[i].motion.as_mut().unwrap();
        m.delta = b;
        m.waypoints = vec![a, c];
        m.weights = vec![2, 1, 3, 4];
        assert!(s.source == wanted);
        assert!(s.handle(&earlier).is_err());
        assert_eq!(s.undo.len(), 1);
        s.handle(&Input::Undo).unwrap();
        assert!(s.source == scene);
        assert!(s.handle(&later).is_err());
        s.handle(&Input::Redo).unwrap();
        assert!(s.source == wanted);
        s.choose_stop(1).unwrap();
        s.handle(&later).unwrap();
        assert!(s.source == scene && s.active_stop == Some(1));
        s.handle(&remove).unwrap();
        let m = s.source.objects[i].motion.as_ref().unwrap();
        assert_eq!(
            (m.delta, &m.waypoints, &m.weights),
            (a, &vec![c], &vec![1, 3, 4])
        );
        assert_eq!(s.active_stop, Some(1));
        s.choose_stop(1).unwrap();
        s.handle(&remove).unwrap();
        let m = s.source.objects[i].motion.as_ref().unwrap();
        assert_eq!(m.delta, c);
        assert!(m.waypoints.is_empty() && m.weights == [3, 4]);
        assert_eq!(s.active_stop, Some(0));
        let final_scene = s.source.clone();
        assert!(s.handle(&remove).is_err());
        assert!(s.source == final_scene);
        s.handle(&Input::Undo).unwrap();
        assert_eq!(
            s.source.objects[i].motion.as_ref().unwrap().waypoints,
            vec![c]
        );
        s.handle(&Input::Redo).unwrap();
        assert!(s.source == final_scene);
    }
    #[test]
    fn path_edit_preview_and_default_stop() {
        let scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let i = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        let mut s = Studio::new(scene.clone()).unwrap();
        s.select_layer(i).unwrap();
        s.update(
            &[
                Input::Key(32),
                Input::ShiftKey(74),
                Input::ShiftKey(8),
                Input::ShiftKey(76),
                Input::Key(32),
            ],
            0,
        );
        assert!(s.source == scene && s.undo.is_empty());
        s.handle(&Input::ShiftKey(8)).unwrap();
        assert_eq!(s.active_stop, Some(1));
        let m = s.source.objects[i].motion.as_ref().unwrap();
        assert!(m.weights.is_empty() && m.waypoints.len() == 1);
        s.handle(&Input::Key(8)).unwrap();
        assert!(
            s.source.objects[i]
                .motion
                .as_ref()
                .unwrap()
                .waypoints
                .is_empty()
        );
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
    fn insert_before_first_and_middle() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let i = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        scene.objects[i].motion.as_mut().unwrap().weights = vec![2, 3, 4, 5];
        let mut s = Studio::new(scene.clone()).unwrap();
        s.select_layer(i).unwrap();
        let p = Point { x: 200, y: 200 };
        let q = Point { x: 340, y: 90 };
        for n in 1..=3 {
            s.choose_stop(n).unwrap();
            let pending = s.update(&[Input::ShiftKey(75), Input::Up], 0);
            assert!(pending.active_point.is_none() && !pending.dirty);
            assert_eq!(s.pending_stop, Some(n - 1));
            let frame = s.update(&[Input::Target(p), Input::TargetDrag(q), Input::Up], 0);
            assert_eq!(frame.active_point, Some(q));
            assert_eq!(s.active_stop, Some(n - 1));
            let mut expected = scene.clone();
            let m = expected.objects[i].motion.as_mut().unwrap();
            let mut points = vec![m.delta, m.waypoints[0], m.waypoints[1]];
            points.insert(n - 1, Point { x: 196, y: -180 });
            m.delta = points.remove(0);
            m.waypoints = points;
            m.weights.insert(n - 1, 1);
            assert!(s.source == expected && s.undo.len() == 1);
            s.handle(&Input::Undo).unwrap();
            assert!(s.source == scene);
            s.handle(&Input::Redo).unwrap();
            assert!(s.source == expected);
            s.handle(&Input::Undo).unwrap();
        }
    }
    #[test]
    fn insertion_guards_and_default() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap())
                .unwrap();
        let i = s
            .source
            .objects
            .iter()
            .position(|o| o.id == "probe")
            .unwrap();
        let insert = Input::ShiftKey(75);
        assert!(s.handle(&insert).is_err());
        s.select_layer(i).unwrap();
        s.update(
            &[
                insert,
                Input::Key(27),
                Input::TargetDrag(Point::default()),
                Input::Up,
            ],
            0,
        );
        assert!(s.pending_stop.is_none() && s.undo.is_empty() && s.source == s.saved);
        s.update(&[insert, Input::Key(9)], 0);
        assert!(s.pending_stop.is_none());
        s.select_layer(i).unwrap();
        s.update(
            &[
                insert,
                Input::Key(32),
                insert,
                Input::Target(Point::default()),
                Input::Up,
                Input::Key(32),
            ],
            0,
        );
        assert!(s.pending_stop.is_none() && s.undo.is_empty() && s.source == s.saved);
        s.update(
            &[insert, Input::Target(Point { x: 144, y: 270 }), Input::Up],
            0,
        );
        let m = s.source.objects[i].motion.as_ref().unwrap();
        assert!(m.weights.is_empty());
        assert_eq!(m.waypoints[1], Point::default());
        assert_eq!(m.waypoints[2], Point { x: 306, y: 175 });
        assert_eq!(s.active_stop, Some(2));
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
        assert!(s.pending_stop.is_none());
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
        assert!(s.handle(&Input::ShiftKey(75)).is_err());
        assert!(s.pending_stop.is_none() && snapshot == s.source);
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
        assert_eq!(a.engine.pick_next(p, Some(0)), Some(0));
        a.update(&[Input::ShiftDown(p), Input::Up], 0);
        assert_eq!(a.engine.pick_next(p, None), None);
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
    fn triangle_nested_click() {
        let scene = Scene::parse(br##"{"version":1,"background":"#000000","objects":[
            {"id":"base","shape":"rect","pos":{"x":100,"y":100},"size":{"x":90,"y":90},"color":"#123456"},
            {"id":"rear","shape":"rect","pos":{"x":10,"y":10},"parent":"base","size":{"x":5,"y":6},"color":"#FFFFFF","on_click":"collect rear"},
            {"id":"top","shape":"triangle","pos":{"x":10,"y":10},"parent":"base","size":{"x":5,"y":6},"color":"#FFFF00","on_click":"collect top"}
        ]}"##).unwrap();
        let mut studio = Studio::new(scene).unwrap();
        let apex = Point { x: 112, y: 110 };
        studio.update(&[Input::Down(apex), Input::Up], 0);
        assert_eq!(studio.selected, Some(2));
        studio.update(&[Input::Key(32), Input::Down(apex), Input::Up], 0);
        assert_eq!(studio.engine.score(), (1, 2));
        assert_eq!(studio.engine.active_position("top"), None);
        assert_eq!(studio.engine.pick(apex), Some(1));
        studio.update(&[Input::Down(apex), Input::Up], 0);
        assert!(studio.engine.won());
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
                .map(|s| (s.pos, s.size, s.shape.clone(), s.rgb))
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
                .map(|s| (s.pos, s.size, s.shape.clone(), s.rgb))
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
    fn shift_click_keeps_target_assignment() {
        let mut s = balloon();
        let sun = Point { x: 740, y: 110 };
        let envelope = Point { x: 116, y: 173 };
        for key in [53, 80] {
            s.update(
                &[
                    Input::Down(sun),
                    Input::Up,
                    Input::Key(key),
                    Input::ShiftDown(envelope),
                    Input::Up,
                ],
                0,
            );
            assert_eq!(s.selected, Some(0));
            assert!(s.drag.is_none());
        }
        assert_eq!(
            s.source.objects[0].on_click.as_deref(),
            Some("play envelope")
        );
        assert_eq!(s.source.objects[0].parent.as_deref(), Some("envelope"));
    }
    #[test]
    fn rename_dialog_edit_history() {
        let mut s = balloon();
        assert!(s.rename_with(|_| panic!()).is_err());
        s.select_layer(15).unwrap();
        s.bind_key(Some(Arrow::Left)).unwrap();
        s.recovered = true;
        let before = s.source.clone();
        let history = s.undo.len();
        s.rename_with(|old| {
            assert_eq!(old, "envelope");
            Ok(None)
        })
        .unwrap();
        s.rename_with(|old| Ok(Some(old.into()))).unwrap();
        for bad in ["stripe", "x-y", "é", "line\nnext", "", &"x".repeat(65)] {
            assert!(s.rename_with(|_| Ok(Some(bad.into()))).is_err());
        }
        assert!(s.rename_with(|_| Err("dialog".into())).is_err());
        assert!(s.source == before && s.undo.len() == history && s.recovered);
        s.rename_with(|_| Ok(Some("Red_2".into()))).unwrap();
        assert_eq!(s.selected, Some(15));
        assert_eq!(s.undo.len(), history + 1);
        let renamed = s.source.clone();
        assert_eq!(renamed.objects[15].key, Some(Arrow::Left));
        assert_eq!(
            renamed.objects[15].on_click.as_deref(),
            Some("toggle Red_2")
        );
        assert_eq!(renamed.objects[16].parent.as_deref(), Some("Red_2"));
        s.handle(&Input::Undo).unwrap();
        assert!(s.source == before);
        s.rename_with(|_| Ok(None)).unwrap();
        s.handle(&Input::Redo).unwrap();
        assert!(s.source == renamed);
        let dir = capture_dir();
        let json = dir.join("new.json");
        let export = dir.join("new.vplay");
        s.save_to(&json, false).unwrap();
        s.save_to(&export, true).unwrap();
        assert!(Scene::read(&json).unwrap() == renamed);
        let mut player = Engine::new(Scene::read(&export).unwrap()).unwrap();
        player.press(Arrow::Left);
        player.advance(4100);
        assert_eq!(
            player.active_position("Red_2"),
            Some(Point { x: 100, y: 82 })
        );
        s.update(&[Input::Key(32), Input::Key(113)], 0);
        assert!(s.preview && s.rename_with(|_| panic!()).is_err() && s.source == renamed);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn rename_size_limit_is_atomic() {
        let mut s = balloon();
        let mut bytes = Vec::new();
        s.source.write_to(&mut bytes).unwrap();
        s.source.objects[15]
            .on_click
            .as_mut()
            .unwrap()
            .push_str(&" ".repeat(2_000_000 - bytes.len()));
        s.source.write_to(&mut std::io::sink()).unwrap();
        s.selected = Some(15);
        let before = s.source.clone();
        assert!(
            s.rename_selected("longer_envelope")
                .unwrap_err()
                .contains("2 MB")
        );
        assert!(s.source == before && s.undo.is_empty());
    }
    #[test]
    fn select_through_nested_shapes() {
        let mut s = balloon();
        let scene = s.source.clone();
        let p = Point { x: 185, y: 173 };
        let next = Input::ShiftDown(p);
        for id in ["panel", "stripe", "envelope", "panel"] {
            let frame = s.update(&[next, Input::Up], 0);
            assert_eq!(s.source.objects[s.selected.unwrap()].id, id);
            assert!(frame.status.contains(id));
        }
        let edge = Point { x: 166, y: 100 };
        // The point lies inside the panel bounds but outside its ellipse.
        s.update(&[Input::ShiftDown(edge), Input::Up], 0);
        assert_eq!(s.source.objects[s.selected.unwrap()].id, "stripe");
        s.update(&[Input::ShiftDown(Point { x: 0, y: 0 }), Input::Up], 0);
        assert!(s.selected.is_none() && s.undo.is_empty() && s.source == scene);
        s.update(
            &[
                Input::Down(p),
                Input::Up,
                next,
                Input::Drag(Point { x: 188, y: 175 }),
                Input::Drag(Point { x: 190, y: 183 }),
                Input::Up,
            ],
            0,
        );
        let i = s.selected.unwrap();
        assert_eq!(s.source.objects[i].id, "stripe");
        assert_eq!(s.source.objects[i].pos, Point { x: 43, y: 10 });
        assert_eq!(s.undo.len(), 1);
        s.update(&[Input::Undo], 0);
        assert!(s.source == scene && s.selected == Some(i));
        s.update(&[next, Input::Up, Input::Redo], 0);
        assert_eq!(s.selected, Some(i));
        assert_eq!(s.engine.world_pos(i), Some(Point { x: 143, y: 92 }));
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
    fn recovery_warning_keeps_live_watch() {
        let mut s = flight()
            .with_controller(std::path::Path::new("../../examples/tickets.vts"))
            .unwrap();
        s.selected = Some(0);
        assert!(
            s.update(&[Input::Key(67), Input::Key(32), Input::Key(89)], 0)
                .dirty
        );
        assert!(s.recovery_warning("denied").contains("tickets:int = 0"));
        s.update(
            &[
                Input::Down(Point { x: 740, y: 110 }),
                Input::Up,
                Input::Key(70),
            ],
            0,
        );
        let warning = s.recovery_warning("denied");
        for expected in ["tickets:int = 1", "Recovery failed", "Press S", "PAUSED"] {
            assert!(warning.contains(expected), "{warning}");
        }
        s.controller_path = Some("../../examples/empty.json".into());
        s.update(&[Input::Key(116)], 0);
        let error = s.recovery_warning("denied");
        assert!(
            error.contains("Reload failed")
                && error.contains("Press S")
                && !error.contains("tickets:int")
        );
        assert_eq!(s.watch, Some(0));
    }
    #[test]
    fn recovery_warning_tracks_inspection() {
        let scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let mut s = Studio::new(scene).unwrap();
        let i = s
            .source
            .objects
            .iter()
            .position(|o| o.id == "probe")
            .unwrap();
        s.select_layer(i).unwrap();
        s.set_weights(vec![1, 2, 1, 2]).unwrap();
        for (event, n, ms) in [
            (Input::ShiftKey(66), 3, 3200),
            (Input::Key(76), 1, 800),
            (Input::Key(74), 3, 3200),
        ] {
            assert!(s.update(&[event], 5000).dirty);
            let status = s.recovery_warning("access denied");
            assert!(status.contains(&format!("Stop {n}")), "{status}");
            assert!(status.contains(&format!("{ms} ms")) && status.contains("PAUSED"));
            assert!(status.contains("Recovery failed") && status.contains("Press S"));
        }
        s.handle(&Input::Key(78)).unwrap();
        assert!(!s.recovery_warning("access denied").contains("Stop "));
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
                assert!(warning.contains("100 ms"));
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
    fn browse_and_edit_inspected_destination() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let i = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        scene.objects[i].motion.as_mut().unwrap().weights = vec![1, 2, 1, 2];
        let mut s = Studio::new(scene.clone()).unwrap();
        s.select_layer(i).unwrap();
        s.handle(&Input::ShiftKey(37)).unwrap();
        s.handle(&Input::Undo).unwrap();
        let [prev, next, space] = [74, 76, 32].map(Input::Key);
        for (event, index, ms) in [
            (Input::ShiftKey(66), 2, 3200),
            (next, 0, 800),
            (prev, 2, 3200),
            (prev, 1, 2400),
        ] {
            let f = s.update(&[event], 7777);
            assert!(s.paused && s.preview && !f.dirty && f.path.is_none());
            assert!(
                f.status.contains(&format!("Stop {}", index + 1))
                    && f.status.contains(&format!("{ms} ms"))
            );
            assert_eq!(s.inspected_stop, Some(index));
            let mut expected = load(&scene).unwrap();
            expected.advance(ms);
            assert_eq!(s.engine.elapsed_ms(), ms);
            for j in 0..scene.objects.len() {
                assert_eq!(s.engine.world_pos(j), expected.world_pos(j));
            }
        }
        let f = s.update(
            &[
                Input::Down(Point { x: 756, y: 270 }),
                Input::Up,
                Input::ShiftKey(8),
                Input::Undo,
                Input::Redo,
                space,
            ],
            500,
        );
        assert_eq!(f.active_point, Some(Point { x: 756, y: 270 }));
        assert!(s.source == scene && s.undo.is_empty() && s.redo.len() == 1);
        let p = Point { x: 600, y: 180 };
        s.update(&[Input::Target(p), Input::Up], 0);
        let mut edited = scene.clone();
        edited.objects[i].motion.as_mut().unwrap().waypoints[0] = Point { x: 456, y: -90 };
        assert!(s.source == edited && s.undo.len() == 1);
        s.handle(&Input::Undo).unwrap();
        assert!(s.source == scene);
    }
    #[test]
    fn browse_transport_and_single_stop() {
        let scene = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        let mut s = Studio::new(scene).unwrap();
        s.select_layer(0).unwrap();
        let inspect = Input::ShiftKey(66);
        let [prev, next, space] = [74, 76, 32].map(Input::Key);
        s.update(&[space, Input::Key(70), next, prev], 0);
        assert!(s.paused && s.inspected_stop.is_none() && s.engine.elapsed_ms() == 0);
        s.handle(&space).unwrap();
        for command in [
            Input::Key(66),
            Input::Key(70),
            Input::Key(78),
            Input::Key(82),
            Input::SeekTenth(2),
        ] {
            s.update(&[inspect, next, prev], 5999);
            assert_eq!(s.engine.elapsed_ms(), 1200);
            assert_eq!(s.inspected_stop, Some(0));
            s.update(&[command, next, prev, space], 0);
            assert!(!s.preview && s.inspected_stop.is_none() && s.active_stop.is_none());
        }
    }
    #[test]
    fn unreachable_stop_keeps_current_preview() {
        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        s.update(&[Input::Key(50), Input::Key(71), Input::Key(65)], 0);
        s.edit_motion(|m| {
            m.period_ms = 3000;
            m.waypoints.push(Point { x: 130, y: 0 });
        })
        .unwrap();
        s.set_limit(Some(2000)).unwrap();
        s.choose_stop(1).unwrap();
        s.handle(&Input::ShiftKey(66)).unwrap();
        let start = s.engine.world_pos(0);
        let f = s.update(&[Input::Key(76)], 5000);
        assert!(f.status.contains("before the round ends") && f.status.contains("Stop 1"));
        assert_eq!(s.engine.world_pos(0), start);
        assert!(s.paused && s.engine.elapsed_ms() == 1000);
        s.handle(&Input::Key(32)).unwrap();
        assert_eq!(s.active_stop, Some(0));
    }
    #[test]
    fn inspect_weighted_stop_and_history() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let i = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        scene.objects[i].motion.as_mut().unwrap().weights = vec![1, 2, 1, 2];
        let mut s = Studio::new(scene.clone()).unwrap();
        let inspect = Input::ShiftKey(66);
        assert!(s.handle(&inspect).is_err());
        s.select_layer(i).unwrap();
        s.handle(&Input::ShiftKey(37)).unwrap();
        s.handle(&Input::Undo).unwrap();
        for (key, ms, x, y) in [
            (None, 3200, 426, 421),
            (Some(76), 800, 426, 71),
            (Some(74), 2400, 732, 246),
        ] {
            if let Some(key) = key {
                s.handle(&Input::Key(key)).unwrap();
            }
            let frame = s.update(
                &[
                    inspect,
                    Input::Down(Point {
                        x: x + 24,
                        y: y + 24,
                    }),
                ],
                9999,
            );
            assert!(s.preview && s.paused && !frame.dirty && frame.path.is_none());
            assert_eq!(s.engine.elapsed_ms(), ms);
            assert_eq!(s.engine.world_pos(i), Some(Point { x, y }));
            assert!(frame.status.contains(&format!("{ms} ms")));
            s.update(&[Input::Key(78), inspect], 999);
            assert_eq!(s.engine.elapsed_ms(), ms + 100);
            let mut expected = load(&scene).unwrap();
            expected.advance(ms + 100);
            assert_eq!(s.engine.world_pos(i), expected.world_pos(i));
            s.handle(&Input::Key(32)).unwrap();
            assert!(s.source == scene && s.selected == Some(i) && s.undo.is_empty());
        }
        s.handle(&Input::Redo).unwrap();
        assert_eq!(s.source.objects[i].pos.x, 119);
    }
    #[test]
    fn inspect_nested_stop_and_rounding() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/balloon.json")).unwrap();
        let i = scene.objects.iter().position(|o| o.id == "basket").unwrap();
        let parent = scene
            .objects
            .iter()
            .position(|o| o.id == "envelope")
            .unwrap();
        let inspect = Input::ShiftKey(66);
        for (period, ms) in [(1600, 800), (1601, 801), (101, 51)] {
            scene.objects[i].motion.as_mut().unwrap().period_ms = period;
            let mut s = Studio::new(scene.clone()).unwrap();
            s.select_layer(i).unwrap();
            s.update(&[inspect], 1200);
            assert_eq!(s.engine.elapsed_ms(), ms);
            let mut expected = load(&scene).unwrap();
            expected.advance(ms);
            assert_eq!(s.engine.world_pos(i), expected.world_pos(i));
            assert_eq!(
                s.engine.world_pos(i),
                Some(
                    expected
                        .world_pos(parent)
                        .unwrap()
                        .offset(Point { x: 50, y: 216 })
                )
            );
        }
    }
    #[test]
    fn inspect_stop_limits() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/ball.json")).unwrap();
        let inspect = Input::ShiftKey(66);
        let mut s = Studio::new(scene.clone()).unwrap();
        s.select_layer(1).unwrap();
        assert!(s.handle(&inspect).is_err());
        s.select_layer(0).unwrap();
        s.handle(&Input::Key(65)).unwrap();
        assert!(s.handle(&inspect).is_err() && !s.preview);
        let m = scene.objects[0].motion.as_mut().unwrap();
        m.waypoints = vec![Point::default(); 15];
        m.weights = vec![100; 17];
        m.weights[0] = 1;
        m.weights[16] = 1;
        m.period_ms = 100;
        let mut s = Studio::new(scene.clone()).unwrap();
        s.select_layer(0).unwrap();
        for n in [1, 16] {
            s.choose_stop(n).unwrap();
            assert!(s.handle(&inspect).is_err());
            assert!(!s.preview && s.active_stop == Some(n - 1) && s.source == scene);
        }
        s.edit_motion(|m| {
            m.period_ms = 3_600_000;
            m.weights = vec![100; 17]
        })
        .unwrap();
        s.handle(&inspect).unwrap();
        assert_eq!(s.engine.elapsed_ms(), 3_388_235);
    }
    #[test]
    fn inspect_stop_deadline() {
        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        s.update(&[Input::Key(50), Input::Key(71), Input::Key(65)], 0);
        s.edit_motion(|m| m.period_ms = 2400).unwrap();
        for deadline in [1199, 1200] {
            s.set_limit(Some(deadline)).unwrap();
            assert!(s.handle(&Input::ShiftKey(66)).is_err());
            assert!(!s.preview && s.engine.elapsed_ms() == 0);
        }
        s.set_limit(Some(1201)).unwrap();
        s.update(&[Input::ShiftKey(66)], 5000);
        assert!(s.preview && s.paused && s.engine.remaining_ms() == Some(1));
    }
    #[test]
    fn destination_markers() {
        use Input::{InspectDestination, Key};
        let mut scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let i = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        let motion = scene.objects[i].motion.as_mut().unwrap();
        motion.weights = vec![1, 2, 1, 2];
        motion.period_ms = 4801;
        let mut s = Studio::new(scene.clone()).unwrap();
        s.select_layer(i).unwrap();
        s.update(&[InspectDestination(1)], 0);
        assert!(s.preview_timeline().is_none());
        s.update(&[Key(32)], 0);
        assert_eq!(
            s.preview_timeline().unwrap().destinations,
            [(0, 167), (1, 500), (2, 667)]
        );
        s.update(&[InspectDestination(1)], 9000);
        assert!(s.paused && s.inspected_stop == Some(1));
        assert_eq!(s.engine.elapsed_ms(), 2401);
        s.update(&[Key(76)], 9000);
        assert_eq!(s.engine.elapsed_ms(), 3201);
        s.update(&[Key(74), Key(32)], 0);
        assert!(!s.preview && s.active_stop == Some(1));
        s.update(&[Input::ShiftKey(66)], 0);
        assert_eq!(s.engine.elapsed_ms(), 2401);
        assert!(s.source == scene && s.undo.is_empty());
        s.update(&[Key(32)], 0);
        s.selected = None;
        s.update(&[Key(32)], 0);
        assert!(s.preview_timeline().unwrap().destinations.is_empty());
        scene.objects[i].motion.as_mut().unwrap().playing = false;
        let mut s = Studio::new(scene).unwrap();
        s.select_layer(i).unwrap();
        s.update(&[Key(32)], 0);
        assert!(s.preview_timeline().unwrap().destinations.is_empty());
        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        s.update(&[Key(50), Key(71), Key(65)], 0);
        s.edit_motion(|m| m.period_ms = 2400).unwrap();
        for (deadline, expected) in [(1200, vec![]), (5000, vec![(0, 240)])] {
            s.set_limit(Some(deadline)).unwrap();
            s.update(&[Key(32)], 0);
            assert_eq!(s.preview_timeline().unwrap().destinations, expected);
            s.update(&[Key(32)], 0);
        }
    }

    #[test]
    fn timeline_nudge() {
        use Input::{InspectDestination, Key, SeekPermille, ShiftKey};
        let scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let mut s = Studio::new(scene.clone()).unwrap();
        s.selected = scene.objects.iter().position(|o| o.id == "probe");
        s.update(&[ShiftKey(188), Key(190)], 0);
        assert!(!s.preview && s.undo.is_empty());
        s.update(&[Key(32)], 0);
        s.update(&[], 9603);
        assert_eq!(s.engine.elapsed_ms(), 9603);
        for (input, t) in [
            (Key(188), 2),
            (ShiftKey(188), 0),
            (Key(190), 1),
            (ShiftKey(190), 11),
            (SeekPermille(1000), 4799),
            (Key(190), 4799),
        ] {
            let frame = s.update(&[input], 9000);
            assert!(s.paused && !frame.dirty);
            assert_eq!(s.engine.elapsed_ms(), t);
            let mut fresh = load(&scene).unwrap();
            fresh.advance(t);
            assert!(
                frame
                    .figures
                    .iter()
                    .map(|a| a.pos)
                    .eq(fresh.frame().iter().map(|a| a.pos))
            );
        }
        s.update(&[InspectDestination(0)], 0);
        assert_eq!(s.inspected_stop, Some(0));
        let t = s.engine.elapsed_ms();
        s.update(&[Key(188)], 9000);
        assert_eq!(s.engine.elapsed_ms(), t - 1);
        assert!(s.inspected_stop.is_none());
        s.update(&[Key(78)], 9000);
        assert_eq!(s.engine.elapsed_ms(), t + 99);
        assert!(s.source == scene && s.saved == scene && s.undo.is_empty());

        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        s.update(&[Key(50), Key(71), Key(32)], 0);
        s.update(&[Key(188)], 42);
        assert!(!s.paused && s.engine.elapsed_ms() == 42);
        s.update(&[Key(32), Key(65), Key(84), Key(32)], 0);
        let before = s.source.clone();
        let edits = s.undo.len();
        s.update(&[Key(16), ShiftKey(190)], 42);
        assert!(s.paused && s.engine.elapsed_ms() == 10);
        s.update(&[Key(70)], 0);
        s.update(&[], 90);
        s.update(&[Input::Up, Key(190)], 30);
        assert!(s.paused && s.engine.elapsed_ms() == 101);
        s.update(&[Key(70)], 0);
        s.update(
            &[Input::Down(Point { x: 0, y: 0 }), Input::Up, Key(188)],
            5000,
        );
        assert!(s.paused && s.engine.elapsed_ms() == 4999);
        s.update(&[SeekPermille(1000), Key(188)], 9000);
        assert!(!s.engine.finished() && s.engine.elapsed_ms() == 4999);
        s.update(&[ShiftKey(190)], 9000);
        assert!(s.engine.finished() && s.paused && s.engine.elapsed_ms() == 5000);
        assert!(s.source == before && s.undo.len() == edits);
    }
    #[test]
    fn scrub_preview() {
        use Input::{Key, SeekPermille};
        let mut scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let lens = scene.objects.iter().position(|o| o.id == "lens").unwrap();
        scene.objects[lens].motion.as_mut().unwrap().period_ms = 2401;
        let mut s = Studio::new(scene.clone()).unwrap();
        s.selected = Some(lens);
        s.update(&[SeekPermille(123)], 0);
        assert_eq!(s.timeline_position(), None);
        s.update(&[Key(32)], 0);
        for (value, time) in [(1000, 2400), (123, 295), (500, 1200), (0, 0)] {
            let frame = s.update(&[SeekPermille(value)], 9000);
            assert_eq!(s.engine.elapsed_ms(), time);
            assert_eq!(s.timeline_position(), Some(value));
            assert!(s.paused && !frame.dirty);
            let mut fresh = load(&scene).unwrap();
            fresh.advance(time);
            assert!(
                frame
                    .figures
                    .iter()
                    .map(|a| a.pos)
                    .eq(fresh.frame().iter().map(|a| a.pos))
            );
        }
        s.selected = None;
        s.update(&[SeekPermille(333)], 0);
        assert_eq!(s.engine.elapsed_ms(), 1598);
        s.update(&[SeekPermille(1001)], 0);
        assert_eq!(s.engine.elapsed_ms(), 1598);
        s.update(&[Key(70)], 0);
        s.update(&[], 4800);
        assert_eq!(s.timeline_position(), Some(333));
        assert!(s.source == scene && s.saved == scene && s.undo.is_empty());
        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        s.update(&[Key(50), Key(71), Key(32)], 0);
        assert_eq!(s.timeline_position(), None);
        s.update(&[Key(32), Key(65), Key(84), Key(32)], 0);
        let before = s.source.clone();
        let edits = s.undo.len();
        s.update(&[SeekPermille(1000)], 9000);
        assert!(s.engine.finished() && s.paused);
        assert_eq!(s.timeline_position(), Some(1000));
        s.update(&[SeekPermille(127)], 9000);
        assert!(!s.engine.finished() && s.paused);
        assert_eq!(s.engine.elapsed_ms(), 635);
        assert!(s.source == before && s.undo.len() == edits);
    }
    #[test]
    fn seek_preview_motion() {
        let mut scene = Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap();
        let probe = scene.objects.iter().position(|o| o.id == "probe").unwrap();
        let lens = scene.objects.iter().position(|o| o.id == "lens").unwrap();
        scene.objects[probe].motion.as_mut().unwrap().weights = vec![1, 2, 1, 2];
        scene.objects[lens].motion.as_mut().unwrap().period_ms = 2401;
        let mut s = Studio::new(scene.clone()).unwrap();
        s.selected = Some(lens);
        s.update(&[Input::SeekTenth(5)], 0);
        assert!(!s.preview && !s.paused && s.selected == Some(lens));
        s.update(&[Input::Key(32)], 500);
        for (selected, digit, ms) in [
            (Some(lens), 9, 2160),
            (Some(0), 5, 2400),
            (None, 1, 480),
            (Some(probe), 0, 0),
        ] {
            s.selected = selected;
            let frame = s.update(&[Input::SeekTenth(digit)], 9000);
            let mut fresh = load(&scene).unwrap();
            fresh.advance(ms);
            assert_eq!(s.engine.elapsed_ms(), ms);
            assert!(s.paused && !frame.dirty && frame.status.contains(&format!("{ms} ms")));
            assert_eq!(frame.figures.len(), fresh.frame().len());
            for (a, b) in frame.figures.iter().zip(fresh.frame()) {
                assert_eq!(a.pos, b.pos);
            }
        }
        s.update(&[Input::SeekTenth(5), Input::Key(70)], 999);
        s.update(&[], 7);
        assert_eq!(s.engine.elapsed_ms(), 2407);
        assert!(s.undo.is_empty() && s.redo.is_empty() && s.source == scene && s.saved == scene);
    }
    #[test]
    fn seek_preview_game() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/empty.json")).unwrap())
                .unwrap();
        s.update(&[Input::Key(50), Input::Key(71), Input::Key(32)], 0);
        let click = Input::Down(Point { x: 450, y: 270 });
        s.update(&[click], 0);
        assert!(s.engine.won());
        let f = s.update(&[Input::SeekTenth(1)], 0);
        assert!(s.engine.won() && f.status.contains("No motion"));
        s.update(
            &[
                Input::Key(32),
                Input::Key(65),
                Input::Key(84),
                Input::Key(32),
            ],
            0,
        );
        let edits = s.undo.len();
        let original = s.source.clone();
        s.update(&[], 6000);
        assert!(s.engine.finished());
        let frame = s.update(&[Input::SeekTenth(9), click], 8000);
        assert!(s.paused && !s.engine.finished() && frame.dirty);
        assert!(frame.status.contains("4500 ms") && frame.status.contains("0/1"));
        let warning = s.recovery_warning("access denied");
        for expected in ["PAUSED", "0/1", "4500 ms", "Recovery failed"] {
            assert!(warning.contains(expected), "{warning}");
        }
        s.update(&[Input::Key(70)], 999);
        s.update(&[], 500);
        assert!(s.engine.finished() && !s.engine.won());
        assert!(s.source == original && s.undo.len() == edits);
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
        assert!(s.handle(&Input::ShiftKey(86)).is_err());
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
                    .map(|s| (s.pos, s.size, s.shape.clone(), s.rgb))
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
