//! Edit 3D overrides while keeping the VM and drawing independent.
mod gizmo;
mod inspector;
use super::{Engine, Frame, Input, Point, Scene, Shape, Studio};
use gizmo::{Drag, Handles, Tool};
use inspector::{Action, DEPTH, Props};
use std::path::Path;
use vetorim_render::{
    Figure,
    three_d::{Camera3D, Instance3D, Mesh3D, Scene3D, Transform3D, Vector3},
};

struct Drawing {
    engine: Engine,
    background: u32,
    ids: Vec<String>,
    defaults: Vec<Props>,
}
fn load(drawing: &Path, script: &Path) -> Result<Drawing, String> {
    let scene = Scene::read(drawing)?;
    if scene.objects.is_empty()
        || scene.objects.len() > 40
        || scene
            .objects
            .iter()
            .any(|o| !matches!(o.shape, Shape::Rect))
    {
        return Err("3D preview requires 1 to 40 rectangle layers".into());
    }
    let background = vetorim_format::rgb(&scene.background)?;
    let linked = Studio::link_scene(&scene, &Studio::read_controller(script)?)?;
    let ids = linked.objects.iter().map(|o| o.id.clone()).collect();
    let defaults = linked
        .objects
        .iter()
        .map(|o| Props::new(o.size.x, o.size.y))
        .collect();
    Ok(Drawing {
        engine: Engine::new(linked)?,
        background,
        ids,
        defaults,
    })
}

fn model(
    engine: &Engine,
    props: &[Props],
    selected: Option<usize>,
) -> Result<(Scene3D, Vec<usize>), String> {
    let mut layers = Vec::new();
    let mut scene = Scene3D::default();
    for (layer, mut f) in engine.indexed_frame() {
        if f.alpha == 0 {
            continue;
        }
        if f.transform.is_some()
            || f.gradient.is_some()
            || f.alpha != 255
            || !matches!(f.shape, Shape::Rect)
        {
            return Err("Use opaque solid rectangles with translation only".into());
        }
        layers.push(layer);
        if Some(layer) == selected {
            f.rgb = 0xffcc55;
        }
        let shade = |n: u32| {
            (((f.rgb >> 16) * n / 100) << 16)
                | ((((f.rgb >> 8) & 255) * n / 100) << 8)
                | ((f.rgb & 255) * n / 100)
        };
        let mesh = Mesh3D::cube([shade(76), shade(51), shade(66), shade(88), f.rgb, shade(36)])?;
        let w = f.size.x as f32;
        let h = f.size.y as f32;
        let [dx, dy, dz, width, height, depth, yaw] = props[layer].0;
        scene.objects.push(Instance3D {
            mesh: mesh.into(),
            transform: Transform3D {
                position: Vector3::new(
                    f.pos.x as f32 + w / 2. - 450. + dx as f32,
                    height as f32 / 2. + dy as f32,
                    270. - f.pos.y as f32 - h / 2. + dz as f32,
                ),
                scale: Vector3::new(width as f32, height as f32, depth as f32),
                rotation: Vector3::new(0., (yaw as f32).to_radians(), 0.),
            },
        });
    }
    Ok((scene, layers))
}

struct Preview {
    engine: Engine,
    background: u32,
    ids: Vec<String>,
    defaults: Vec<Props>,
    props: Vec<Props>,
    undo: Vec<Vec<Props>>,
    redo: Vec<Vec<Props>>,
    tool: Tool,
    snap: bool,
    drag: Option<Drag>,
    panel_x: i32,
    notice: Option<String>,
    selected: Option<usize>,
    yaw: f32,
    pitch: f32,
    distance: f32,
    paused: bool,
    warning: Option<String>,
}
impl Preview {
    fn open(drawing: &Path, script: &Path) -> Result<Self, String> {
        let Drawing {
            engine,
            background,
            ids,
            defaults,
        } = load(drawing, script)?;
        model(&engine, &defaults, None)?;
        Ok(Self {
            engine,
            background,
            props: defaults.clone(),
            defaults,
            ids,
            undo: Vec::new(),
            redo: Vec::new(),
            tool: Tool::Move,
            snap: true,
            drag: None,
            panel_x: 640,
            notice: None,
            selected: None,
            yaw: 0.48,
            pitch: 0.57,
            distance: 950.,
            paused: false,
            warning: None,
        })
    }
    fn camera(&self) -> Camera3D {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let position =
            Vector3::new(0., 38., 0.) + Vector3::new(-sy * cp, sp, -cy * cp) * self.distance;
        Camera3D::new(position, Vector3::new(self.pitch, self.yaw, 0.), 770., 4.).unwrap()
    }
    fn edit(&mut self, action: Action, drawing: &Path) {
        let Some(i) = self.selected else { return };
        let mut next = self.props.clone();
        self.notice = None;
        match action {
            Action::Close => self.selected = None,
            Action::Ignore => return,
            Action::Reset => next[i] = self.defaults[i],
            Action::Step(key, sign) => next[i].step(key, sign),
            Action::Save => match inspector::save(drawing, &self.ids, &self.props) {
                Ok(n) => self.notice = Some(format!("SAVED 3D SNAPSHOT {n:04}")),
                Err(e) => {
                    self.warning = Some(e);
                    return;
                }
            },
            Action::Load => match inspector::load(drawing, &self.ids) {
                Ok((n, values)) => {
                    next = values;
                    self.notice = Some(format!("LOADED 3D SNAPSHOT {n:04}"));
                }
                Err(e) => {
                    self.warning = Some(e);
                    return;
                }
            },
        }
        self.warning = None;
        self.commit(next);
    }
    fn commit(&mut self, next: Vec<Props>) {
        if next != self.props {
            if self.undo.len() == 64 {
                self.undo.remove(0);
            }
            self.undo.push(std::mem::replace(&mut self.props, next));
            self.redo.clear();
        }
    }
    fn finish_drag(&mut self, cancel: bool) {
        if let Some(d) = self.drag.take() {
            let after = std::mem::replace(&mut self.props[d.layer], d.before);
            if !cancel && after != d.before {
                let mut next = self.props.clone();
                next[d.layer] = after;
                self.commit(next);
            }
        }
    }
    fn handles(&self, scene: &Scene3D, layers: &[usize]) -> Option<Handles> {
        let i = self.selected?;
        let index = layers.iter().position(|&source| source == i)?;
        Handles::new(&self.camera(), scene.objects[index].transform, self.tool)
    }
    fn choose_tool(&mut self, n: usize) {
        self.notice = None;
        match n {
            0 => self.tool = Tool::Move,
            1 => self.tool = Tool::Size,
            2 => self.tool = Tool::Turn,
            _ => self.snap = !self.snap,
        }
    }
    fn update(&mut self, inputs: &[Input], ms: u64, drawing: &Path, script: &Path) {
        if !self.paused && self.drag.is_none() {
            self.engine.advance(ms);
        }
        for input in inputs {
            if let Some(d) = self.drag {
                match *input {
                    Input::Drag(point) => {
                        self.props[d.layer] = d.changed(point, self.props[d.layer]);
                        continue;
                    }
                    Input::Up => {
                        self.finish_drag(false);
                        continue;
                    }
                    Input::Key(27) | Input::Undo => {
                        self.finish_drag(true);
                        continue;
                    }
                    Input::Down(_) | Input::Target(_) => self.finish_drag(false),
                    _ => continue,
                }
            }
            match *input {
                Input::Key(n @ 49..=51) => self.choose_tool(n as usize - 49),
                Input::Key(71) => self.choose_tool(3),
                Input::Down(point) if point.y < 54 => {
                    if let Some(n) = gizmo::button(point) {
                        self.choose_tool(n);
                    }
                }
                Input::Down(point)
                    if (0..900).contains(&point.x) && (54..485).contains(&point.y) =>
                {
                    if self.selected.is_some()
                        && let Some(action) = inspector::hit(self.panel_x, point)
                    {
                        self.edit(action, drawing);
                        continue;
                    }
                    self.notice = None;
                    if let Ok((scene, layers)) = model(&self.engine, &self.props, None) {
                        if let Some(index) = self.selected
                            && let Some(h) = self.handles(&scene, &layers)
                            && let Some(d) =
                                h.begin(point, index, self.props[index], self.tool, self.snap)
                        {
                            self.drag = Some(d);
                            self.warning = None;
                            continue;
                        }
                        self.panel_x = if point.x > 620 { 12 } else { 640 };
                        self.selected = scene
                            .pick(&self.camera(), point)
                            .ok()
                            .flatten()
                            .map(|i| layers[i]);
                    }
                }
                Input::Key(81) => self.edit(Action::Step(DEPTH, -1), drawing),
                Input::Key(69) => self.edit(Action::Step(DEPTH, 1), drawing),
                Input::Key(70) => self.edit(Action::Reset, drawing),
                Input::Undo | Input::Redo => {
                    let (from, to) = if matches!(input, Input::Undo) {
                        (&mut self.undo, &mut self.redo)
                    } else {
                        (&mut self.redo, &mut self.undo)
                    };
                    if let Some(values) = from.pop() {
                        to.push(std::mem::replace(&mut self.props, values));
                        self.notice = None;
                        self.warning = None;
                    }
                }
                Input::Key(65) => self.yaw -= 0.12,
                Input::Key(68) => self.yaw += 0.12,
                Input::Key(87) => self.pitch = (self.pitch + 0.09).min(1.45),
                Input::Key(83) => self.pitch = (self.pitch - 0.09).max(0.08),
                Input::Key(90) => self.distance = (self.distance - 60.).max(500.),
                Input::Key(88) => self.distance = (self.distance + 60.).min(1800.),
                Input::Key(32) => self.paused = !self.paused,
                Input::Key(82) => match Self::open(drawing, script) {
                    Ok(fresh) => {
                        let (yaw, pitch, distance, paused) =
                            (self.yaw, self.pitch, self.distance, self.paused);
                        *self = Self {
                            yaw,
                            pitch,
                            distance,
                            paused,
                            tool: self.tool,
                            snap: self.snap,
                            ..fresh
                        };
                    }
                    Err(e) => {
                        self.notice = None;
                        self.warning = Some(e);
                    }
                },
                Input::Arrow(key) if !self.paused => self.engine.press(key),
                _ => {}
            }
        }
        self.yaw = self.yaw.rem_euclid(std::f32::consts::TAU);
    }
    fn tick(&mut self, inputs: &[Input], ms: u64, drawing: &Path, script: &Path) -> Frame {
        self.update(inputs, ms, drawing, script);
        #[cfg(windows)]
        if !vetorim_render::stage_has_capture() {
            self.finish_drag(false);
        }
        self.frame()
    }
    fn frame(&self) -> Frame {
        let (mut figures, status) =
            match model(&self.engine, &self.props, self.selected).and_then(|(scene, layers)| {
                let mut figures = Vec::new();
                if self.snap {
                    gizmo::grid(&mut figures, &self.camera());
                }
                figures.extend(scene.figures(&self.camera())?);
                if let Some(i) = self.selected
                    && let Some(h) = self.handles(&scene, &layers)
                {
                    h.draw(&mut figures, self.tool, self.props[i].0[6]);
                }
                Ok(figures)
            }) {
                Ok(f) => (
                    f,
                    self.warning
                        .clone()
                        .unwrap_or_else(|| "Vetorim Studio   /   3D preview".into()),
                ),
                Err(e) => (vec![], e),
            };
        for (y, h) in [(0, 54), (485, 55)] {
            figures.push(Figure {
                shape: Shape::Rect,
                pos: Point { x: 0, y },
                size: Point { x: 900, y: h },
                rgb: 0x0a1225,
                alpha: 240,
                gradient: None,
                transform: None,
            });
        }
        let label = if self.warning.is_some() {
            "ACTION FAILED"
        } else if self.paused {
            "PAUSED"
        } else {
            "3D PREVIEW"
        };
        if let Some(i) = self.selected {
            inspector::panel(&mut figures, self.panel_x, &self.ids[i], self.props[i]);
        }
        gizmo::toolbar(&mut figures, self.tool, self.snap);
        let hint = if self.drag.is_some() {
            "DRAGGING   ESC CANCEL"
        } else if self.selected.is_some() && cfg!(target_os = "macos") {
            "DRAG HANDLES   CMD Z / CMD SHIFT Z"
        } else if self.selected.is_some() {
            "DRAG HANDLES   CTRL Z/Y HISTORY"
        } else {
            "CLICK A COLUMN   WASD ORBIT   Z/X ZOOM"
        };
        for (x, y, scale, text, rgb) in [
            (24, 21, 3, label, 0x6ffadb),
            (24, 505, 2, self.notice.as_deref().unwrap_or(hint), 0xe4effc),
            (566, 505, 2, "SPACE PAUSE    R RELOAD", 0x6ffadb),
        ] {
            figures.push(Figure {
                shape: Shape::Text(text.to_owned().try_into().unwrap()),
                pos: Point { x, y },
                size: Point {
                    x: (text.len() as i32 * 6 - 1) * scale,
                    y: 7 * scale,
                },
                rgb,
                alpha: 255,
                gradient: None,
                transform: None,
            });
        }
        Frame {
            dirty: false,
            active_point: None,
            path: None,
            background: self.background,
            figures,
            selected: None,
            status,
        }
    }
}
pub(super) fn run(args: Vec<std::path::PathBuf>) -> Result<(), String> {
    let [drawing, script, rest @ ..] = args.as_slice() else {
        return Err("Expected drawing and script".into());
    };
    let mut preview = Preview::open(drawing, script)?;
    if let [flag] = rest
        && flag == "--select"
    {
        return Err("Expected a layer ID after --select".into());
    }
    let rest = if let [flag, id, tail @ ..] = rest
        && flag == "--select"
    {
        let id = id.to_str().ok_or("Expected layer ID")?;
        preview.selected = Some(
            preview
                .ids
                .iter()
                .position(|v| v == id)
                .ok_or("Unknown 3D layer")?,
        );
        tail
    } else {
        rest
    };
    let rest = if let [flag, tail @ ..] = rest
        && flag == "--tool"
    {
        let [tool, tail @ ..] = tail else {
            return Err("Expected a tool after --tool".into());
        };
        preview.tool = match tool.to_str() {
            Some("move") => Tool::Move,
            Some("size") => Tool::Size,
            Some("turn") => Tool::Turn,
            _ => return Err("Expected move, size or turn".into()),
        };
        tail
    } else {
        rest
    };
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    if let [output] = rest {
        let f = preview.frame();
        let pixels = vetorim_render::gpu::Offscreen::new()?.draw(f.background, &f.figures)?;
        return vetorim_render::bitmap::write_new(output, &pixels);
    }
    if !rest.is_empty() {
        return Err(
            "Usage: vetorim-studio --preview-3d drawing.json controller.vts [--select id] [--tool move|size|turn] [new.bmp]".into(),
        );
    }
    vetorim_render::run_3d_preview("Vetorim Studio - 3D Preview", |inputs, ms| {
        preview.tick(inputs, ms, drawing, script)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetorim_format::Arrow;
    #[test]
    fn mouse_panel_edits_and_history() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let (drawing, script) = (root.join("spires.json"), root.join("spires.vts"));
        let mut p = Preview::open(&drawing, &script).unwrap();
        let click = |x, y| Input::Down(Point { x, y });
        let mut inputs = vec![Input::Key(32), click(450, 264)];
        for row in 0..7 {
            inputs.push(click(860, 120 + 42 * row));
        }
        p.update(&inputs, 0, &drawing, &script);
        let i = p.selected.unwrap();
        assert_eq!(p.ids[i], "probe");
        assert_eq!(p.props[i].0, [8, 8, 8, 70, 102, 70, 5]);
        assert_eq!(p.props[..i], p.defaults[..i]);
        let (scene, _) = model(&p.engine, &p.props, p.selected).unwrap();
        let t = scene.objects.last().unwrap().transform;
        assert_eq!(t.position, Vector3::new(8., 59., 8.));
        assert_eq!(t.scale, Vector3::new(70., 102., 70.));
        assert_eq!(t.rotation.y, 5_f32.to_radians());
        assert!(p.frame().figures.len() <= 512);
        p.update(&[click(810, 462), Input::Undo], 0, &drawing, &script);
        assert_eq!(p.props[i].0[6], 5);
        p.update(&[Input::Redo], 0, &drawing, &script);
        assert_eq!(p.props, p.defaults);
        p.update(
            &[Input::Undo, click(744, 120), Input::Redo],
            0,
            &drawing,
            &script,
        );
        assert_eq!(p.props[i].0[0], 0);
        assert_eq!(p.props[i].0[6], 5);
        p.update(&[click(861, 83)], 0, &drawing, &script);
        assert_eq!(p.selected, None);
    }

    #[test]
    fn save_restore_and_invalid_snapshot_preserve_sources() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let tmp = std::env::temp_dir().join(format!(
            "vetorim-3d-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&tmp).unwrap();
        let (drawing, script) = (tmp.join("spires.json"), root.join("spires.vts"));
        let original = std::fs::read(root.join("spires.json")).unwrap();
        std::fs::write(&drawing, &original).unwrap();
        let click = |x, y| Input::Down(Point { x, y });
        let mut p = Preview::open(&drawing, &script).unwrap();
        p.update(
            &[click(450, 264), Input::Key(69), click(704, 428)],
            0,
            &drawing,
            &script,
        );
        let one = tmp.join("spires.json.v3d-0001");
        let first = std::fs::read(&one).unwrap();
        let expected = p.props.clone();
        let mut q = Preview::open(&drawing, &script).unwrap();
        q.update(&[click(450, 264), click(799, 428)], 0, &drawing, &script);
        assert_eq!(q.props, expected);
        q.update(&[Input::Key(69), click(704, 428)], 0, &drawing, &script);
        assert_eq!(std::fs::read(&one).unwrap(), first);
        let two = tmp.join("spires.json.v3d-0002");
        assert_ne!(std::fs::read(&two).unwrap(), first);
        let mut reverse = q.ids.clone();
        reverse.reverse();
        let (index, loaded) = inspector::load(&drawing, &reverse).unwrap();
        assert_eq!(index, 2);
        assert!(loaded.iter().rev().eq(q.props.iter()));
        reverse[0] = "renamed".into();
        assert!(inspector::load(&drawing, &reverse).is_err());
        std::fs::write(&two, b"Vetorim3D 1\nbad\n").unwrap();
        p.update(&[click(799, 428)], 0, &drawing, &script);
        assert!(p.warning.is_some());
        assert_eq!(p.props, expected);
        assert_eq!(std::fs::read(&drawing).unwrap(), original);
        for file in [one, two, drawing] {
            std::fs::remove_file(file).unwrap();
        }
        std::fs::remove_dir(tmp).unwrap();
    }
    #[test]
    fn select_adjust_pause_reset_and_reload() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let drawing = root.join("spires.json");
        let script = root.join("spires.vts");
        let mut p = Preview::open(&drawing, &script).unwrap();
        let click = Input::Down(Point { x: 450, y: 264 });
        let original = p.engine.frame();
        p.update(
            &[Input::Key(32), click, Input::Key(69)],
            0,
            &drawing,
            &script,
        );
        let i = p.selected.unwrap();
        assert_eq!(i, p.defaults.len() - 1);
        assert_eq!(p.props[i].0[DEPTH], 70);
        let (scene, layers) = model(&p.engine, &p.props, p.selected).unwrap();
        assert_eq!(layers.last(), Some(&i));
        assert_eq!(
            scene.objects.last().unwrap().transform.scale,
            Vector3::new(62., 94., 70.)
        );
        assert!(
            p.frame()
                .figures
                .iter()
                .any(|f| f.rgb == 0xffcc55 && matches!(f.shape, Shape::Path(_)))
        );
        assert!(original == p.engine.frame());
        p.update(
            &[Input::Down(Point { x: 450, y: 20 }), Input::Key(82)],
            0,
            &drawing,
            &drawing,
        );
        assert_eq!(p.selected, Some(i));
        assert_eq!(p.props[i].0[DEPTH], 70);
        p.update(
            &[Input::Down(Point { x: 0, y: 54 }), Input::Key(81)],
            0,
            &drawing,
            &script,
        );
        assert_eq!(p.selected, None);
        assert_eq!(p.props[i].0[DEPTH], 70);
        p.update(
            &[click, Input::Key(81), Input::Key(81)],
            0,
            &drawing,
            &script,
        );
        assert_eq!(p.props[i].0[DEPTH], 54);
        p.update(&[Input::Key(70)], 0, &drawing, &script);
        assert_eq!(p.props, p.defaults);
        p.update(&[Input::Key(81); 10], 0, &drawing, &script);
        assert_eq!(p.props[i].0[DEPTH], 1);
        p.props[i].0[DEPTH] = 9999;
        p.update(&[Input::Key(69)], 0, &drawing, &script);
        assert_eq!(p.props[i].0[DEPTH], 10000);
        assert!(p.frame().figures.len() <= 512);
        assert_eq!(p.props[..i], p.defaults[..i]);
        p.update(&[Input::Key(69), Input::Key(82)], 0, &drawing, &script);
        assert_eq!(p.selected, None);
        assert!(p.paused && p.props == p.defaults);
    }
    #[test]
    fn script_orbit_pause_and_reload() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let drawing = root.join("spires.json");
        let script = root.join("spires.vts");
        let mut p = Preview::open(&drawing, &script).unwrap();
        let pos = |p: &Preview| {
            model(&p.engine, &p.props, p.selected)
                .unwrap()
                .0
                .objects
                .last()
                .unwrap()
                .transform
                .position
        };
        let start = pos(&p);
        let before = p.frame();
        assert!(before.figures.len() > 100 && before.figures.len() <= 512);
        p.update(&[Input::Arrow(Arrow::Right)], 0, &drawing, &script);
        assert_eq!(pos(&p).x, start.x + 92.);
        p.update(
            &[Input::Key(32), Input::Arrow(Arrow::Left), Input::Key(65)],
            10,
            &drawing,
            &script,
        );
        assert_eq!(pos(&p).x, start.x + 92.);
        assert_ne!(before.figures[0].pos, p.frame().figures[0].pos);
        p.update(&[Input::Key(82)], 0, &drawing, &drawing);
        assert!(p.warning.is_some());
        assert_eq!(pos(&p).x, start.x + 92.);
        p.update(
            &[Input::Key(82), Input::Key(32), Input::Arrow(Arrow::Up)],
            0,
            &drawing,
            &script,
        );
        assert!(p.warning.is_none());
        assert_eq!(pos(&p).z, start.z + 92.);
        assert_eq!(pos(&p).x, start.x);
    }
}
