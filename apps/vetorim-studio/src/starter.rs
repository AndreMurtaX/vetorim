use super::{Scene, Studio};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[cfg(any(windows, test))]
fn diagnostic_position(message: &str) -> (usize, usize) {
    let mut fields = message.splitn(3, ':');
    let mut number = || fields.next()?.parse::<usize>().ok().filter(|&n| n > 0);
    match (number(), number(), fields.next()) {
        (Some(row), Some(column), Some(_)) => (row, column),
        _ => (1, 1),
    }
}

impl Studio {
    fn starter_text(&self) -> Result<String, String> {
        if self.controller.is_some() {
            return Err("A controller is already attached".into());
        }
        let layer = self
            .selected
            .and_then(|i| self.source.objects.get(i))
            .ok_or("Select a layer first")?;
        let id = &layer.id;
        let distinct = |name: &str| {
            if id == name {
                format!("{name}_")
            } else {
                name.to_owned()
            }
        };
        let class = distinct("Interaction");
        let count = distinct("clicks");
        let handler = distinct("onClick");
        let event = distinct("event");
        let (kind, action) = if layer.motion.is_some() {
            ("MovieClip", format!("\n        {id}.toggle();"))
        } else {
            ("Sprite", String::new())
        };
        Ok(format!(
            "public class {class} {{
    public var {id}:{kind};
    private var {count}:int = 0;

    public function {class}() {{
        {id}.addEventListener(MouseEvent.CLICK, {handler});
    }}

    private function {handler}({event}:MouseEvent):void {{
        {count}++;{action}
    }}
}}
"
        ))
    }

    fn group_text(&self, ids: &[&str]) -> Result<String, String> {
        use std::fmt::Write as _;
        if ids.len() < 2 {
            return Err("Choose at least two layer IDs".into());
        }
        let mut selected = std::collections::HashSet::new();
        let mut layers = Vec::new();
        for &id in ids {
            if !selected.insert(id) {
                return Err(format!("Repeated layer: {id}"));
            }
            let layer = self
                .source
                .objects
                .iter()
                .find(|o| o.id == id)
                .ok_or_else(|| format!("Unknown layer: {id}"))?;
            layers.push((id, layer.motion.is_some()));
        }
        // Suffixes vary in length independently of the number of collisions.
        let unique = |base: &str| {
            let mut name = base.to_owned();
            let mut n = 0;
            while selected.contains(name.as_str()) {
                n += 1;
                name = format!("{base}{n}");
            }
            name
        };
        let class = unique("Interaction");
        let count = unique("clicks");
        let toggle = unique("toggleTrack");
        let click = unique("onClick");
        let event = unique("event");
        let mut text = format!("public class {class} {{\n");
        for (id, animated) in &layers {
            let kind = if *animated { "MovieClip" } else { "Sprite" };
            writeln!(text, "    public var {id}:{kind};").unwrap();
        }
        writeln!(
            text,
            "    public var {count}:int = 0;\n\n    public function {class}() {{"
        )
        .unwrap();
        for (id, animated) in &layers {
            let handler = if *animated { &toggle } else { &click };
            writeln!(
                text,
                "        {id}.addEventListener(MouseEvent.CLICK, {handler});"
            )
            .unwrap();
        }
        text.push_str("    }\n");
        for (animated, handler) in [(true, toggle), (false, click)] {
            if layers.iter().any(|(_, motion)| *motion == animated) {
                writeln!(
                    text,
                    "\n    private function {handler}({event}:MouseEvent):void {{"
                )
                .unwrap();
                if animated {
                    writeln!(text, "        {event}.currentTarget.toggle();").unwrap();
                }
                writeln!(text, "        {count}++;\n    }}").unwrap();
            }
        }
        text.push_str("}\n");
        Ok(text)
    }

    // F7, F8 and F9 share validation and exclusive destination creation.
    fn write_project(&self, script: &str, destination: Option<&Path>) -> Result<PathBuf, String> {
        self.link(script)?;
        let mut drawing = Vec::new();
        self.source.write_to(&mut drawing)?;
        for index in 1..=9999 {
            let dir = destination.map_or_else(
                || self.draft_dir.join(format!("project-{index}.vproj")),
                Path::to_owned,
            );
            match fs::create_dir(&dir) {
                Ok(()) => {}
                Err(e)
                    if destination.is_none() && e.kind() == std::io::ErrorKind::AlreadyExists =>
                {
                    continue;
                }
                Err(e) => return Err(e.to_string()),
            }
            for (file, data) in [
                ("controller.vts", script.as_bytes()),
                ("scene.json", drawing.as_slice()),
            ] {
                fs::File::create_new(dir.join(file))
                    .and_then(|mut out| out.write_all(data))
                    .map_err(|e| format!("Incomplete {}/{file}: {e}", dir.display()))?;
            }
            return Ok(dir);
        }
        Err("Project copy limit reached".into())
    }

    pub(super) fn copy_project(&self) -> Result<String, String> {
        let script = self
            .controller
            .as_deref()
            .ok_or("Attach a controller first")?;
        let dir = self.write_project(script, None)?;
        Ok(format!(
            "Project copy: {} in {}",
            dir.file_name().unwrap().to_string_lossy(),
            self.draft_dir.display()
        ))
    }

    fn require_design_mode(&self) -> Result<(), String> {
        if self.preview
            || self.drag.is_some()
            || self.drag_start.is_some()
            || self.targeting
            || self.choosing_action.is_some()
            || self.choosing_parent
            || self.pending_stop.is_some()
        {
            return Err("Finish editing and leave preview first".into());
        }
        Ok(())
    }

    #[cfg(any(windows, test))]
    pub(super) fn check_draft(source: &Scene, text: &str) -> Result<(), (String, (usize, usize))> {
        Self::link_scene(source, text).map(|_| ()).map_err(|error| {
            let position = diagnostic_position(&error);
            (error, position)
        })
    }

    #[cfg(any(windows, test))]
    pub(super) fn edit_controller_with(
        &mut self,
        mut choose: impl FnMut(&str, &str, (usize, usize), &Scene) -> Result<Option<String>, String>,
    ) -> Result<String, String> {
        self.require_design_mode()?;
        let mut text = self.controller.clone().ok_or("Attach a controller first")?;
        let mut position = (self.click_details().map_or(1, |(_, line)| line), 1);
        let mut note = String::from("Save creates and attaches a new project copy. Esc cancels.");
        loop {
            let Some(next) = choose(&text, &note, position, &self.source)? else {
                return Ok("Controller edit canceled".into());
            };
            text = next;
            match self.write_project(&text, None) {
                Ok(dir) => {
                    self.controller_path = Some(dir.join("controller.vts"));
                    self.controller = Some(text);
                    return Ok(format!(
                        "Created {}/controller.vts in {}",
                        dir.file_name().unwrap().to_string_lossy(),
                        self.draft_dir.display()
                    ));
                }
                Err(err) => {
                    position = diagnostic_position(&err);
                    note = format!("Cannot save. {err}");
                }
            }
        }
    }

    fn panel_ready(&self) -> Result<(), String> {
        self.require_design_mode()?;
        if self.controller.is_some() {
            return Err("A controller is already attached".into());
        }
        if self
            .source
            .objects
            .iter()
            .any(|o| o.on_click.is_some() || o.code.is_some() || o.key.is_some())
        {
            return Err("Use a drawing without actions or arrow assignments".into());
        }
        Ok(())
    }

    pub(super) fn insert_panel(&mut self) -> Result<String, String> {
        self.panel_ready()?;
        let next = super::recipe::apply(
            self.source.clone(),
            include_str!("../../../examples/controls.recipe"),
        )?;
        let text = next.panel_text()?;
        next.link(&text)?;
        let selected = next
            .source
            .objects
            .iter()
            .position(|o| o.id == "deck")
            .ok_or("Missing deck")?;
        self.commit_tree(next.source, selected)?;
        Ok("Playback panel inserted | File > Create playback controller".into())
    }

    fn panel_text(&self) -> Result<String, String> {
        use std::fmt::Write as _;
        self.panel_ready()?;
        let layers = &self.source.objects;
        for (name, parent) in [
            ("shadow", None),
            ("deck", None),
            ("pausePad", Some("deck")),
            ("amber", Some("pausePad")),
            ("bar1", Some("pausePad")),
            ("bar2", Some("pausePad")),
            ("resumePad", Some("deck")),
            ("go", Some("resumePad")),
        ] {
            if !layers
                .iter()
                .any(|o| o.id == name && o.motion.is_none() && o.parent.as_deref() == parent)
            {
                return Err(format!(
                    "Expected static playback panel layer {name} in its original hierarchy"
                ));
            }
        }
        let tracks: Vec<_> = layers
            .iter()
            .filter(|o| o.motion.is_some())
            .map(|o| o.id.as_str())
            .collect();
        if !(1..=14).contains(&tracks.len()) {
            return Err("Choose a drawing with 1 to 14 animated layers".into());
        }
        let distinct = |base: &str| {
            let mut name = base.to_owned();
            while tracks.contains(&name.as_str()) {
                name.push('_');
            }
            name
        };
        let class = distinct("Playback");
        let hold = distinct("hold");
        let release = distinct("release");
        let event = distinct("event");
        let pauses = distinct("pauses");
        let resumes = distinct("resumes");
        let mut text = format!(
            "public class {class} {{\n    public var pausePad:Button;\n    public var resumePad:Button;\n    public var amber:Sprite;\n"
        );
        for id in &tracks {
            writeln!(text, "    public var {id}:MovieClip;").unwrap();
        }
        // The two state changes and fourteen tracks fill the entire handler.
        let count = tracks.len() < 14;
        if count {
            writeln!(
                text,
                "    public var {pauses}:int = 0;\n    public var {resumes}:int = 0;"
            )
            .unwrap();
        }
        writeln!(
            text,
            "
    public function {class}() {{
        pausePad.addEventListener(MouseEvent.CLICK, {hold});
        resumePad.addEventListener(MouseEvent.CLICK, {release});
        pausePad.bindKey(Keyboard.LEFT);
        resumePad.bindKey(Keyboard.RIGHT);
    }}"
        )
        .unwrap();
        for (method, action, counter, enabled) in [
            (&hold, "pause", &pauses, false),
            (&release, "play", &resumes, true),
        ] {
            writeln!(
                text,
                "\n    private function {method}({event}:MouseEvent):void {{"
            )
            .unwrap();
            if enabled {
                text.push_str("        if (pausePad.enabled");
                for id in &tracks {
                    write!(text, " && {id}.playing").unwrap();
                }
                text.push_str(") { return; }\n");
            }
            for id in &tracks {
                writeln!(text, "        {id}.{action}();").unwrap();
            }
            if count {
                writeln!(text, "        {counter}++;").unwrap();
            }
            writeln!(
                text,
                "        pausePad.enabled = {enabled};\n        amber.visible = {enabled};\n    }}"
            )
            .unwrap();
        }
        text.push_str("}\n");
        Ok(text)
    }

    pub(super) fn bind_panel(&mut self) -> Result<String, String> {
        let text = self.panel_text()?;
        self.attach_new_project(text)
    }

    pub(super) fn generate_controller(&mut self, all_tracks: bool) -> Result<String, String> {
        self.require_design_mode()?;
        let text = if all_tracks {
            if self.controller.is_some() {
                return Err("A controller is already attached".into());
            }
            let ids: Vec<_> = self
                .source
                .objects
                .iter()
                .filter(|o| o.motion.is_some())
                .map(|o| o.id.as_str())
                .collect();
            if ids.len() < 2 {
                return Err(
                    "F9 needs at least two animated layers. Select a layer and use F8 for one"
                        .into(),
                );
            }
            self.group_text(&ids)?
        } else {
            self.starter_text()?
        };
        self.attach_new_project(text)
    }

    fn attach_new_project(&mut self, text: String) -> Result<String, String> {
        let dir = self.write_project(&text, None)?;
        self.controller_path = Some(dir.join("controller.vts"));
        self.controller = Some(text);
        Ok(format!(
            "Created {}/controller.vts  |  Space Preview  |  Y Watch",
            dir.file_name().unwrap().to_string_lossy()
        ))
    }
}

fn template_source(name: &str) -> Result<(Studio, &'static str), String> {
    let (drawing, script): (&[u8], &str) = match name {
        "starlock" => (
            include_bytes!("../../../examples/starlock.json"),
            include_str!("../../../examples/starlock.vts"),
        ),
        "tidepost" => (
            include_bytes!("../../../examples/tidepost.json"),
            include_str!("../../../examples/tidepost.vts"),
        ),
        _ => return Err("Unknown template. Choose starlock or tidepost.".into()),
    };
    Ok((Studio::new(Scene::parse(drawing)?)?, script))
}

#[cfg(windows)]
pub(super) fn new_template(name: &str, directory: &Path) -> Result<PathBuf, String> {
    let (mut studio, script) = template_source(name)?;
    studio.draft_dir = directory.to_owned();
    studio.write_project(script, None)
}

pub(super) fn template(name: &str, out: &Path) -> Result<(), String> {
    let (studio, script) = template_source(name)?;
    if !out
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("vproj"))
    {
        return Err("Choose a new .vproj directory".into());
    }
    studio.write_project(script, Some(out))?;
    println!("Created {}", out.display());
    Ok(())
}

pub(super) fn project(source: &Path, controller: &Path, out: &Path) -> Result<(), String> {
    for (path, extension) in [(source, "json"), (controller, "vts"), (out, "vproj")] {
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(extension))
        {
            return Err(format!("Expected a .{extension} path: {}", path.display()));
        }
    }
    if !source.is_file() {
        return Err(format!("Expected a drawing file: {}", source.display()));
    }
    let studio = Studio::new(Scene::read(source)?)?;
    let script = Studio::read_controller(controller)
        .map_err(|e| format!("{}: {e}", controller.display()))?;
    studio.write_project(&script, Some(out))?;
    println!("Created {}", out.display());
    Ok(())
}

pub(super) fn controls(source: &Path, out: &Path) -> Result<(), String> {
    if !out
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("vproj"))
    {
        return Err("Choose a new .vproj directory".into());
    }
    let mut s = Studio::new(Scene::read(source)?)?;
    s.insert_panel()?;
    s.write_project(&s.panel_text()?, Some(out))?;
    println!("Created {}", out.display());
    Ok(())
}

pub(super) fn group(source: &Path, ids: &[&str], out: &Path) -> Result<(), String> {
    if !out
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("vproj"))
    {
        return Err("Choose a new .vproj directory".into());
    }
    let s = Studio::new(Scene::read(source)?)?;
    s.write_project(&s.group_text(ids)?, Some(out))?;
    println!("Created {}", out.display());
    Ok(())
}

pub(super) fn run(source: &Path, layer: &str, out: &Path) -> Result<(), String> {
    if !out
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("vproj"))
    {
        return Err("Choose a new .vproj directory".into());
    }
    let mut s = Studio::new(Scene::read(source)?)?;
    s.selected = Some(
        s.source
            .objects
            .iter()
            .position(|o| o.id == layer)
            .ok_or("Unknown layer")?,
    );
    s.write_project(&s.starter_text()?, Some(out))?;
    println!("Created {}", out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Input, Point, startup, tests::capture_dir};
    fn flight() -> Studio {
        Studio::new(Scene::parse(include_bytes!("../../../examples/flight.json")).unwrap()).unwrap()
    }

    #[test]
    fn built_in_templates_reopen_without_replacing_edits() {
        let root = capture_dir();
        let missing = root.join("unknown.vproj");
        assert!(template("other", &missing).is_err() && !missing.exists());
        for name in ["starlock", "tidepost"] {
            let bad = root.join(format!("{name}.json"));
            assert!(template(name, &bad).is_err() && !bad.exists());
            let dest = root.join(format!("My {name}.vproj"));
            template(name, &dest).unwrap();
            let (opened, _) = startup(Some(dest.clone().into_os_string()), None, false).unwrap();
            let (source, _) = startup(
                Some(format!("../../examples/{name}.json").into()),
                Some(format!("../../examples/{name}.vts").into()),
                false,
            )
            .unwrap();
            assert!(
                opened.compile_for_playback().unwrap() == source.compile_for_playback().unwrap()
            );
            let script = dest.join("controller.vts");
            fs::write(&script, "user draft").unwrap();
            assert!(template(name, &dest).is_err());
            assert_eq!(fs::read_to_string(script).unwrap(), "user draft");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn playback_panel_roundtrip() {
        use Input::{BindPanel, Down, InsertPanel, Key, Redo, Undo, Up};
        let root = capture_dir();
        let mut s = flight();
        s.selected = Some(0);
        s.draft_dir.clone_from(&root);
        fs::write(root.join("project-1.vproj"), "keep").unwrap();
        let original = s.source.clone();
        assert!(s.update(&[BindPanel], 0).status.contains("failed"));
        let frame = s.update(&[InsertPanel, Key(49)], 0);
        assert!(
            frame.dirty && frame.status.contains("inserted"),
            "{}",
            frame.status
        );
        assert!(s.source.objects.len() == original.objects.len() + 8 && s.undo.len() == 1);
        assert_eq!(s.source.objects[s.selected.unwrap()].id, "deck");
        let edited = s.source.clone();
        assert!(s.update(&[InsertPanel], 0).status.contains("failed"));
        assert!(s.source == edited && s.undo.len() == 1);
        s.update(&[Undo], 0);
        assert!(s.source == original && s.selected == Some(0));
        s.update(&[Redo], 0);
        assert!(s.source == edited && s.controller.is_none());
        let status = s.update(&[BindPanel, Undo], 0).status;
        assert!(status.contains("project-2.vproj"), "{status}");
        assert!(s.source == edited && s.undo.len() == 1);
        assert_eq!(
            fs::read_to_string(root.join("project-1.vproj")).unwrap(),
            "keep"
        );
        let path = root.join("project-2.vproj");
        let (mut reopened, _) = startup(Some(path.into_os_string()), None, false).unwrap();
        for studio in [&mut s, &mut reopened] {
            assert!(studio.insert_panel().is_err() && studio.bind_panel().is_err());
            studio.update(&[Key(32), Down(Point { x: 387, y: 477 }), Up], 0);
            let frame = studio.update(&[Down(Point { x: 387, y: 477 }), Up], 800);
            assert!(frame.status.contains("pauses: 1"), "{}", frame.status);
            assert_eq!(
                studio.engine.active_position("envelope"),
                Some(Point { x: 100, y: 82 })
            );
            let frame = studio.update(&[Down(Point { x: 504, y: 483 }), Up], 0);
            assert!(frame.status.contains("resumes: 1"), "{}", frame.status);
            assert!(studio.update(&[Key(116)], 0).status.contains("pauses: 0"));
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn playback_panel_limits() {
        let mut s = flight();
        let motion = s
            .source
            .objects
            .iter()
            .find_map(|o| o.motion.clone())
            .unwrap();
        for o in &mut s.source.objects {
            o.motion = None;
        }
        assert!(s.insert_panel().is_err());
        s.targeting = true;
        s.source.objects[0].motion = Some(motion.clone());
        assert!(s.insert_panel().is_err());
        s.targeting = false;
        s.source.objects[0].on_click = Some("toggle sun".into());
        assert!(s.insert_panel().is_err());
        s.source.objects[0].on_click = None;
        s.source.objects[0].id = "pausePad".into();
        assert!(s.insert_panel().is_err());
        assert!(s.undo.is_empty() && s.controller.is_none());
        s.source.objects[0].id = "event".into();
        s.source.objects[0].motion.as_mut().unwrap().playing = false;
        s.insert_panel().unwrap();
        let text = s.panel_text().unwrap();
        assert!(text.contains("event_:MouseEvent"));
        let mut engine = crate::Engine::new(s.link(&text).unwrap()).unwrap();
        engine.press(vetorim_format::Arrow::Right);
        assert!(engine.game_status().unwrap().contains("resumes: 1"));
        for (i, id) in ["hold", "release", "pauses", "resumes", "Playback", "event_"]
            .iter()
            .enumerate()
        {
            s.source.objects[i + 1].id = (*id).into();
        }
        for o in &mut s.source.objects[..14] {
            o.motion = Some(motion.clone());
        }
        let text = s.panel_text().unwrap();
        assert!(text.contains("event__:MouseEvent") && !text.contains(":int"));
        s.link(&text).unwrap();
        s.source.objects[14].motion = Some(motion.clone());
        assert!(s.panel_text().is_err());
        s.source.objects[14].motion = None;
        let pad = s
            .source
            .objects
            .iter_mut()
            .find(|o| o.id == "resumePad")
            .unwrap();
        pad.motion = Some(motion);
        assert!(s.panel_text().is_err());
    }

    #[test]
    fn check_script_draft() {
        let root = capture_dir();
        let path = root.join("original.vts");
        let original = include_str!("../../../examples/dispatch.vts");
        let changed = original.replace("clicks++;", "clicks += 3;");
        fs::write(&path, original).unwrap();
        let mut s = flight().with_controller(&path).unwrap();
        s.draft_dir.clone_from(&root);
        let before = s.source.clone();
        let program = s.compile_for_playback().unwrap();
        for save in [false, true] {
            s.edit_controller_with(|text, _, _, drawing| {
                assert_eq!(text, original);
                let (error, pos) = Studio::check_draft(drawing, "/*🎨*/ broken").unwrap_err();
                assert_eq!(pos, (1, 7), "{error}");
                let missing = changed.replace("envelope", "unknownLayer");
                assert!(Studio::check_draft(drawing, &missing).is_err());
                Studio::check_draft(drawing, &changed).unwrap();
                assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
                Ok(save.then(|| changed.clone()))
            })
            .unwrap();
            assert!(s.source == before);
            assert_eq!(fs::read_to_string(&path).unwrap(), original);
            if !save {
                assert_eq!(s.controller_path.as_ref(), Some(&path));
                assert!(s.compile_for_playback().unwrap() == program);
            }
        }
        assert!(s.compile_for_playback().unwrap() != program);
        assert_eq!(
            fs::read_to_string(root.join("project-1.vproj/controller.vts")).unwrap(),
            changed
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn editor_diagnostic_position() {
        for msg in [
            "",
            "I/O failure",
            "C:\\draft: denied",
            "7:",
            "1:2",
            "0:4: bad",
            "5:0: bad",
        ] {
            assert_eq!(diagnostic_position(msg), (1, 1));
        }
        let root = capture_dir();
        let path = root.join("script.vts");
        let original = include_str!("../../../examples/dispatch.vts");
        fs::write(&path, original).unwrap();
        let mut s = flight().with_controller(&path).unwrap();
        s.draft_dir.clone_from(&root);
        let invalid = "\u{feff}/*🎨*/\tbroken";
        let mut calls = 0;
        s.edit_controller_with(|text, note, pos, _| {
            calls += 1;
            if calls == 1 {
                return Ok(Some(invalid.to_string()));
            }
            assert_eq!(text, invalid);
            assert!(note.contains("1:7:"), "{note}");
            assert_eq!(pos, (1, 7));
            Ok(None)
        })
        .unwrap();
        assert_eq!(calls, 2);
        assert_eq!(s.controller.as_deref(), Some(original));
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn edit_controller_copy() {
        use Input::{Down, Key, Up};
        let root = capture_dir();
        let path = root.join("original.vts");
        let original = include_str!("../../../examples/dispatch.vts");
        let changed = original.replace("clicks++;", "clicks += 3;");
        fs::write(&path, original).unwrap();
        fs::write(root.join("project-1.vproj"), "keep").unwrap();
        let mut s = flight();
        s.draft_dir.clone_from(&root);
        s.attach_controller(&path).unwrap();
        fs::write(&path, "external edit").unwrap();
        s.selected = Some(0);
        s.update(&[Key(67)], 0);
        s.selected = s.source.objects.iter().position(|o| o.id == "badge");
        let history = (
            s.source.clone(),
            s.saved.clone(),
            s.undo.clone(),
            s.redo.clone(),
            s.selected,
        );
        assert!(!s.undo.is_empty());
        let lf = original.replace("\r\n", "\n");
        for variant in [
            lf.replace('\n', "\r"),
            lf.replacen('\n', "\r", 4).replacen('\n', "\r\n", 5),
        ] {
            s.controller = Some(variant.clone());
            s.edit_controller_with(|text, _, position, _| {
                assert_eq!(text, variant);
                assert_eq!(position, (15, 1));
                Ok(None)
            })
            .unwrap();
            assert_eq!(s.controller.as_ref(), Some(&variant));
        }
        s.controller = Some(original.into());
        let mut calls = 0;
        s.message = s
            .edit_controller_with(|text, note, position, _| {
                calls += 1;
                if calls == 1 {
                    assert_eq!((text, position), (original, (15, 1)));
                    return Ok(Some("// note\r// header\r    broken".into()));
                }
                assert_eq!(calls, 2);
                assert_eq!(text, "// note\r// header\r    broken");
                assert_eq!(position, (3, 5));
                assert!(note.starts_with("Cannot save. 3:5:"), "{note}");
                assert!(note.starts_with("Cannot save."));
                Ok(Some(changed.clone()))
            })
            .unwrap();
        assert_eq!(calls, 2);
        assert!(
            s.recovery_warning("denied")
                .contains("project-2.vproj/controller.vts")
        );
        assert!(
            history
                == (
                    s.source.clone(),
                    s.saved.clone(),
                    s.undo.clone(),
                    s.redo.clone(),
                    s.selected
                )
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "external edit");
        assert_eq!(
            fs::read_to_string(root.join("project-1.vproj")).unwrap(),
            "keep"
        );
        let dir = root.join("project-2.vproj");
        let saved = dir.join("controller.vts");
        assert_eq!(s.controller_path.as_ref(), Some(&saved));
        assert_eq!(fs::read_to_string(&saved).unwrap(), changed);
        let (mut copy, _) = startup(Some(dir.into_os_string()), None, false).unwrap();
        for studio in [&mut s, &mut copy] {
            let frame = studio.update(&[Key(32), Down(Point { x: 185, y: 315 }), Up], 0);
            assert!(frame.status.contains("clicks: 3"), "{}", frame.status);
        }
        fs::write(saved, changed.replace("clicks:int = 0", "clicks:int = 7")).unwrap();
        assert!(s.update(&[Key(116)], 0).status.contains("clicks: 7"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn edit_controller_cancel_and_failure() {
        let root = capture_dir();
        let mut s = flight();
        s.draft_dir.clone_from(&root);
        assert!(s.edit_controller_with(|_, _, _, _| panic!()).is_err());
        let path = root.join("original.vts");
        let original = include_str!("../../../examples/dispatch.vts");
        fs::write(&path, original).unwrap();
        s.attach_controller(&path).unwrap();
        s.preview = true;
        assert!(s.edit_controller_with(|_, _, _, _| panic!()).is_err());
        s.preview = false;
        s.targeting = true;
        assert!(s.edit_controller_with(|_, _, _, _| panic!()).is_err());
        s.targeting = false;
        assert!(
            s.edit_controller_with(|_, _, _, _| Err("dialog failed".into()))
                .is_err()
        );
        for next in ["broken", original] {
            if next == original {
                s.draft_dir.clone_from(&path);
            }
            let mut first = true;
            let result = s
                .edit_controller_with(|text, note, _, _| {
                    if first {
                        first = false;
                        return Ok(Some(next.into()));
                    }
                    assert_eq!(text, next);
                    assert!(note.starts_with("Cannot save."));
                    Ok(None)
                })
                .unwrap();
            assert!(result.contains("canceled"));
            assert_eq!(s.controller.as_deref(), Some(original));
            assert_eq!(s.controller_path.as_ref(), Some(&path));
            assert_eq!(fs::read_to_string(&path).unwrap(), original);
            assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn starter_preview_and_reload() {
        use Input::{Down, Key, Up};
        for (id, x, y) in [("sun", 740, 110), ("envelope", 185, 173)] {
            let root = capture_dir();
            fs::write(root.join("project-1.vproj"), "keep").unwrap();
            let mut s = flight();
            s.draft_dir.clone_from(&root);
            s.selected = Some(0);
            s.update(&[Key(67)], 0);
            s.selected = s.source.objects.iter().position(|o| o.id == id);
            let before = (
                s.source.clone(),
                s.saved.clone(),
                s.undo.clone(),
                s.redo.clone(),
                s.selected,
            );
            let frame = s.update(&[Key(119), Key(49)], 0);
            assert!(
                frame.dirty && frame.status.contains("project-2.vproj"),
                "{}",
                frame.status
            );
            assert!(
                before
                    == (
                        s.source.clone(),
                        s.saved.clone(),
                        s.undo.clone(),
                        s.redo.clone(),
                        s.selected
                    )
            );
            let dir = root.join("project-2.vproj");
            let path = dir.join("controller.vts");
            let text = fs::read_to_string(&path).unwrap();
            assert_eq!(s.controller_path.as_ref(), Some(&path));
            assert_eq!(
                fs::read_to_string(root.join("project-1.vproj")).unwrap(),
                "keep"
            );
            let (copy, _) = startup(Some(dir.into_os_string()), None, false).unwrap();
            assert!(copy.compile_for_playback().unwrap() == s.compile_for_playback().unwrap());
            let warning = s.recovery_warning("denied");
            for part in [
                "Recovery failed",
                "Press S",
                "project-2.vproj/controller.vts",
            ] {
                assert!(warning.contains(part), "{warning}");
            }
            assert!(s.update(&[Key(119)], 0).status.contains("already attached"));
            let warning = s.recovery_warning("denied");
            for part in [
                "Recovery failed",
                "Press S",
                "Controller creation failed",
                "already attached",
            ] {
                assert!(warning.contains(part), "{warning}");
            }
            s.update(&[Key(32), Key(89), Down(Point { x, y }), Up], 0);
            assert_eq!(s.watched_value().as_deref(), Some("clicks:int = 1"));
            s.update(&[Key(119)], 0);
            assert!(!root.join("project-3.vproj").exists());
            fs::write(&path, text.replace("clicks:int = 0", "clicks:int = 7")).unwrap();
            s.update(&[Key(116)], 0);
            s.update(&[Key(89)], 0);
            assert_eq!(s.watched_value().as_deref(), Some("clicks:int = 7"));
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn all_tracks_shortcut() {
        use Input::{Down, Key, Up};
        let root = capture_dir();
        let mut s = flight();
        s.draft_dir.clone_from(&root);
        s.selected = None;
        let before = s.source.clone();
        let f9 = Key(120);
        s.targeting = true;
        assert!(s.generate_controller(true).is_err());
        s.targeting = false;
        s.update(&[Key(32)], 0);
        assert!(s.update(&[f9], 0).status.contains("leave preview"));
        s.update(&[Key(32)], 0);
        assert!(fs::read_dir(&root).unwrap().next().is_none());
        fs::create_dir(root.join("project-1.vproj")).unwrap();
        let frame = s.update(&[f9, Key(49), f9], 0);
        assert!(frame.status.contains("project-2.vproj"), "{}", frame.status);
        assert!(s.source == before && s.selected.is_none() && s.undo.is_empty());
        let dir = root.join("project-2.vproj");
        let text = fs::read_to_string(dir.join("controller.vts")).unwrap();
        assert_eq!(text, s.group_text(&["envelope", "basket"]).unwrap());
        assert!(s.update(&[f9], 0).status.contains("already attached"));
        assert!(!root.join("project-3.vproj").exists());
        let (mut copy, _) = startup(Some(dir.into_os_string()), None, false).unwrap();
        assert!(copy.compile_for_playback().unwrap() == s.compile_for_playback().unwrap());
        copy.update(&[Key(32)], 0);
        for (x, y, total) in [(740, 110, 0), (185, 173, 1), (185, 315, 2)] {
            let f = copy.update(&[Down(Point { x, y }), Up], 0);
            assert!(
                f.status.contains(&format!("clicks: {total}")),
                "{}",
                f.status
            );
            if total > 0 {
                copy.update(&[], 800);
                assert_eq!(
                    copy.engine.active_position("envelope"),
                    Some(Point { x: 100, y: 82 })
                );
                assert_eq!(
                    copy.engine.active_position("badge"),
                    Some(Point { x: 174, y: 304 })
                );
            }
        }
        let mut single = flight();
        single.draft_dir.clone_from(&root);
        for o in &mut single.source.objects {
            if o.id != "basket" {
                o.motion = None;
            }
        }
        assert!(single.generate_controller(true).unwrap_err().contains("F8"));
        assert!(!root.join("project-3.vproj").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn shared_starter() {
        let s = flight();
        let root = capture_dir();
        let dir = root.join("Shared.vproj");
        let text = s.group_text(&["envelope", "basket", "sun"]).unwrap();
        assert_eq!(text.matches(".currentTarget.toggle()").count(), 1);
        s.write_project(&text, Some(&dir)).unwrap();
        assert!(s.write_project(&text, Some(&dir)).is_err());
        let (mut copy, _) = startup(Some(dir.into_os_string()), None, false).unwrap();
        assert!(copy.source == s.source);
        assert!(
            copy.update(&[Input::Key(32)], 0)
                .status
                .contains("clicks: 0")
        );
        for (i, (x, y)) in [(185, 173), (185, 310), (740, 110)].into_iter().enumerate() {
            let f = copy.update(&[Input::Down(Point { x, y }), Input::Up], 0);
            assert!(f.status.contains(&format!("clicks: {}", i + 1)));
        }
        for ids in [&["envelope", "basket"], &["sun", "badge"]] {
            s.link(&s.group_text(ids).unwrap()).unwrap();
        }
        let mut collision = flight();
        let ids = [
            "Interaction",
            "event",
            "clicks",
            "clicks1",
            "toggleTrack",
            "onClick",
        ];
        for (i, id) in ids.iter().enumerate() {
            collision.selected = Some(i);
            collision.rename_selected(id).unwrap();
        }
        let named = collision.group_text(&ids).unwrap();
        assert!(named.contains("public var clicks2:int"));
        collision.link(&named).unwrap();
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn starter_names_and_rejections() {
        let mut s = flight();
        let root = capture_dir();
        s.draft_dir.clone_from(&root);
        s.selected = None;
        assert!(s.generate_controller(false).is_err());
        s.selected = Some(0);
        for id in ["event", "Interaction", "onClick", "clicks"] {
            s.rename_selected(id).unwrap();
            s.link(&s.starter_text().unwrap()).unwrap();
        }
        for id in ["123", "class"] {
            s.rename_selected(id).unwrap();
            assert!(s.generate_controller(false).is_err());
        }
        assert!(s.controller.is_none() && fs::read_dir(&root).unwrap().count() == 0);
        fs::remove_dir(root).unwrap();
    }
}
