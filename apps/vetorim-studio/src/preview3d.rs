//! A read-only 3D interpretation of rectangular layers driven by the existing VM.
use super::{Engine, Frame, Input, Point, Scene, Shape, Studio};
use std::path::Path;
use vetorim_render::{
    Figure,
    three_d::{Camera3D, Instance3D, Mesh3D, Scene3D, Transform3D, Vector3},
};

fn load(drawing: &Path, script: &Path) -> Result<(Engine, u32), String> {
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
    Ok((Engine::new(linked)?, background))
}

fn model(engine: &Engine) -> Result<Scene3D, String> {
    let mut scene = Scene3D::default();
    for f in engine.frame() {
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
        let shade = |n: u32| {
            (((f.rgb >> 16) * n / 100) << 16)
                | ((((f.rgb >> 8) & 255) * n / 100) << 8)
                | ((f.rgb & 255) * n / 100)
        };
        let mesh = Mesh3D::cube([shade(76), shade(51), shade(66), shade(88), f.rgb, shade(36)])?;
        let w = f.size.x as f32;
        let h = f.size.y as f32;
        scene.objects.push(Instance3D {
            mesh: mesh.into(),
            transform: Transform3D {
                position: Vector3::new(
                    f.pos.x as f32 + w / 2. - 450.,
                    h / 2.,
                    270. - f.pos.y as f32 - h / 2.,
                ),
                scale: Vector3::new(w, h, w),
                ..Default::default()
            },
        });
    }
    Ok(scene)
}

struct Preview {
    engine: Engine,
    background: u32,
    yaw: f32,
    pitch: f32,
    distance: f32,
    paused: bool,
    warning: Option<String>,
}
impl Preview {
    fn open(drawing: &Path, script: &Path) -> Result<Self, String> {
        let (engine, background) = load(drawing, script)?;
        model(&engine)?;
        Ok(Self {
            engine,
            background,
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
    fn update(&mut self, inputs: &[Input], ms: u64, drawing: &Path, script: &Path) {
        if !self.paused {
            self.engine.advance(ms);
        }
        for input in inputs {
            match *input {
                Input::Key(65) => self.yaw -= 0.12,
                Input::Key(68) => self.yaw += 0.12,
                Input::Key(87) => self.pitch = (self.pitch + 0.09).min(1.45),
                Input::Key(83) => self.pitch = (self.pitch - 0.09).max(0.08),
                Input::Key(90) => self.distance = (self.distance - 60.).max(500.),
                Input::Key(88) => self.distance = (self.distance + 60.).min(1800.),
                Input::Key(32) => self.paused = !self.paused,
                Input::Key(82) => match Self::open(drawing, script) {
                    Ok(fresh) => {
                        self.engine = fresh.engine;
                        self.background = fresh.background;
                        self.warning = None;
                    }
                    Err(e) => self.warning = Some(e),
                },
                Input::Arrow(key) if !self.paused => self.engine.press(key),
                _ => {}
            }
        }
        self.yaw = self.yaw.rem_euclid(std::f32::consts::TAU);
    }
    fn frame(&self) -> Frame {
        let (mut figures, status) =
            match model(&self.engine).and_then(|scene| scene.figures(&self.camera())) {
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
            "RELOAD FAILED"
        } else if self.paused {
            "PAUSED"
        } else {
            "3D PREVIEW"
        };
        for (x, y, scale, text, rgb) in [
            (24, 21, 3, label, 0x6ffadb),
            (
                24,
                505,
                2,
                "ARROWS MOVE    WASD ORBIT    Z/X ZOOM",
                0xe4effc,
            ),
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
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    if let [output] = rest {
        let f = preview.frame();
        let pixels = vetorim_render::gpu::Offscreen::new()?.draw(f.background, &f.figures)?;
        return vetorim_render::bitmap::write_new(output, &pixels);
    }
    if !rest.is_empty() {
        return Err(
            "Usage: vetorim-studio --preview-3d drawing.json controller.vts [new.bmp]".into(),
        );
    }
    vetorim_render::run("Vetorim Studio - 3D Preview", |inputs, ms| {
        preview.update(inputs, ms, drawing, script);
        preview.frame()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetorim_format::Arrow;
    #[test]
    fn script_orbit_pause_and_reload() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let drawing = root.join("spires.json");
        let script = root.join("spires.vts");
        let mut p = Preview::open(&drawing, &script).unwrap();
        let pos = |p: &Preview| {
            model(&p.engine)
                .unwrap()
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
