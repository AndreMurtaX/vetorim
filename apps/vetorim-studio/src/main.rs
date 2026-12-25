mod recovery;
use vetorim_engine::Engine;
use vetorim_format::{Motion, Object, Point, Scene, Shape};
use vetorim_render::{Frame, Input};

const DEMO: &[u8] = include_bytes!("../../../examples/lago.json");
type Snapshot = (Scene, Option<usize>);
struct Studio {
    saved: Scene,
    recovered: bool,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    drag_start: Option<Snapshot>,
    source: Scene,
    engine: Engine,
    preview: bool,
    selected: Option<usize>,
    drag: Option<Point>,
    message: String,
}
fn load(source: &Scene) -> Result<Engine, String> {
    Engine::new(source.compile(vetorim_compiler::compile)?)
}
impl Studio {
    fn new(source: Scene) -> Result<Self, String> {
        Ok(Self {
            saved: source.clone(),
            recovered: false,
            undo: vec![],
            redo: vec![],
            drag_start: None,
            engine: load(&source)?,
            source,
            preview: false,
            selected: None,
            drag: None,
            message: String::new(),
        })
    }
    fn save_in(&mut self, dir: &std::path::Path, export: bool) -> Result<String, String> {
        let scene = if export {
            self.source.compile(vetorim_compiler::compile)?
        } else {
            self.source.clone()
        };
        let ext = if export { "vplay" } else { "json" };
        for i in 1..=9999 {
            let name = dir.join(format!("rascunho-{i}.{ext}"));
            if !std::path::Path::new(&name).exists() {
                scene.save_new(&name)?;
                if !export {
                    self.saved = self.source.clone();
                    self.recovered = false;
                }
                return Ok(format!(
                    "Salvo em {}",
                    std::path::absolute(&name)
                        .map_err(|e| e.to_string())?
                        .display()
                ));
            }
        }
        Err("Limite de rascunhos atingido".into())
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
    fn handle(&mut self, input: &Input) -> Result<(), String> {
        // Modificadores e teclas sem ação não encerram o arraste.
        if let Input::Key(k) = input
            && !matches!(
                k,
                32 | 33 | 34 | 37 | 39 | 46 | 49..=51 | 65 | 67 | 68 | 69 | 83 | 187 | 189
            )
        {
            return Ok(());
        }
        if !matches!(input, Input::Drag(_) | Input::Target(_)) {
            if let Some(start) = self.drag_start.take() {
                self.remember(start)
            }
            self.drag = None;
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
                self.engine = load(&self.source)?;
                self.drag = None;
                self.message.clear();
            }
            Input::Down(p) if self.preview => self.engine.click(p),
            Input::Key(k @ (83 | 69)) => {
                self.message = self.save_in(std::path::Path::new("."), k == 69)?;
            }
            Input::Undo | Input::Redo => unreachable!(),
            _ if self.preview => {}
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
            Input::Target(p) => {
                if let Some(i) = self.selected
                    && self.source.objects[i].motion.is_some()
                {
                    if self.drag_start.is_none() {
                        self.drag_start = Some((self.source.clone(), self.selected));
                    }
                    let o = &mut self.source.objects[i];
                    if let Some(m) = &mut o.motion {
                        m.delta = Point {
                            x: (p.x - o.pos.x - o.size.x / 2).clamp(-10000, 10000),
                            y: (p.y - o.pos.y - o.size.y / 2).clamp(-10000, 10000),
                        };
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
                if (49..=51).contains(&k) || (k == 68 && selected.is_some()) {
                    let id = (1..)
                        .map(|n| format!("obj{n}"))
                        .find(|id| !next.objects.iter().any(|o| &o.id == id))
                        .unwrap();
                    if k == 68 {
                        let i = selected.unwrap();
                        let mut copy = next.objects[i].clone();
                        if let Some(action) = &copy.on_click {
                            let mut words = action.split_whitespace();
                            if let (Some(op), Some(target)) = (words.next(), words.next())
                                && target == copy.id
                            {
                                copy.on_click = Some(format!("{op} {id}"));
                            }
                        }
                        copy.id = id;
                        // Preserve o deslocamento dentro dos limites do formato.
                        let shift =
                            |n: i32, limit: i32| if n + 16 >= limit { n - 16 } else { n + 16 };
                        copy.pos.x = shift(copy.pos.x, 900);
                        copy.pos.y = shift(copy.pos.y, 540);
                        next.objects.insert(i + 1, copy);
                        selected = Some(i + 1);
                    } else {
                        selected = Some(next.objects.len());
                        next.objects.push(Object {
                            id,
                            shape: [Shape::Rect, Shape::Ellipse, Shape::Triangle]
                                [(k - 49) as usize],
                            pos: Point { x: 410, y: 230 },
                            size: Point { x: 80, y: 80 },
                            color: "#FF7966".into(),
                            motion: None,
                            on_click: None,
                            code: None,
                        });
                    }
                } else if let Some(i) = selected {
                    let o = &mut next.objects[i];
                    match k {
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
    fn update(&mut self, inputs: &[Input], ms: u64) -> Frame {
        for input in inputs {
            if let Err(e) = self.handle(input) {
                self.message = e
            }
        }
        if self.preview {
            self.engine.advance(ms)
        }
        let track = self.selected.filter(|_| !self.preview).and_then(|i| {
            let o = &self.source.objects[i];
            let m = o.motion.as_ref()?;
            let a = Point {
                x: o.pos.x + o.size.x / 2,
                y: o.pos.y + o.size.y / 2,
            };
            Some((a, a.offset(m.delta), m))
        });
        let status = if !self.message.is_empty() {
            self.message.clone()
        } else if self.preview {
            "PRÉVIA     •     Espaço   Editar      |      Clique nos objetos interativos      |      E   Exportar".into()
        } else if let Some((_, _, m)) = track {
            format!(
                "Movimento    |    ← →   {} ms     |    Botão direito   Destino     |    A   {}     |    Espaço   Prévia     |    S   Salvar",
                m.period_ms,
                if m.playing {
                    "Início automático"
                } else {
                    "Início pausado"
                }
            )
        } else {
            let id = self
                .selected
                .map_or("STUDIO", |i| self.source.objects[i].id.as_str());
            format!(
                "{id}    |    1 2 3   Forma      C   Cor      +/−   Tamanho      A   Animar      Espaço   Prévia      S   Salvar      E   Exportar"
            )
        };
        let dirty = self.recovered || self.saved != self.source;
        let status = if dirty { format!("* {status}") } else { status };
        Frame {
            dirty,
            path: track.map(|(a, b, _)| (a, b)),
            background: self.engine.background,
            figures: self.engine.frame(),
            selected: if self.preview { None } else { self.selected },
            status,
        }
    }
}
fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1).peekable();
    let recover = args.peek().is_some_and(|p| p == "--recover");
    if recover {
        args.next();
    }
    let path = args.next();
    if args.next().is_some() {
        return Err("Uso: vetorim-studio [--recover] [cena.json]".into());
    }
    let key = match &path {
        Some(p) => std::path::absolute(p)
            .map_err(|e| e.to_string())?
            .into_os_string()
            .into_string()
            .map_err(|_| "Caminho de projeto inválido")?,
        None => "demo:lago".into(),
    };
    let mut backup = recovery::Backup::new(".vetorim-recovery".into(), key);
    let mut studio = if recover {
        let mut s = Studio::new(backup.recover()?)?;
        s.recovered = true;
        s.message = "Cópia recuperada. Pressione S para salvar em um novo JSON.".into();
        s
    } else {
        Studio::new(match path {
            Some(p) => Scene::read(p)?,
            None => Scene::parse(DEMO)?,
        })?
    };
    let mut warning = None;
    vetorim_render::run("Vetorim Studio", |inputs, ms| {
        let mut frame = studio.update(inputs, ms);
        match backup.tick(&studio.source, frame.dirty, ms) {
            Err(e) => warning = Some(e),
            Ok(()) if !frame.dirty || backup.current(&studio.source) => warning = None,
            _ => {}
        }
        if let Some(e) = &warning {
            frame.status = format!("Falha na cópia de recuperação. Use S para salvar. {e}");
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
        for f in ["rascunho-1.json", "rascunho-1.vplay"] {
            std::fs::remove_file(dir.join(f)).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn layers_and_copy() {
        let mut a =
            Studio::new(Scene::parse(include_bytes!("../../../examples/bola.json")).unwrap())
                .unwrap();
        a.selected = Some(0);
        a.handle(&Input::Key(68)).unwrap();
        let copy = &a.source.objects[1];
        assert_eq!(copy.on_click.as_deref(), Some("toggle obj1"));
        assert_eq!(a.source.objects[2].on_click.as_deref(), Some("reset bola"));
        let p = Point { x: 230, y: 270 };
        assert_eq!(a.engine.pick(p), Some(1));
        a.handle(&Input::Key(34)).unwrap();
        assert_eq!(a.selected, Some(0));
        assert_eq!(a.engine.pick(p), Some(1));
        assert_eq!(a.source.objects[1].id, "bola");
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
        assert_eq!(a.source.objects[3].on_click.as_deref(), Some("reset bola"));
    }
    #[test]
    fn copy_roundtrip() {
        let mut a = demo();
        a.selected = a.source.objects.iter().position(|o| o.id == "sol");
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
        let mut scene = Scene::parse(include_bytes!("../../../examples/bola.json")).unwrap();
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
            Studio::new(Scene::parse(include_bytes!("../../../examples/bola.json")).unwrap())
                .unwrap();
        a.selected = Some(0);
        let p = Point { x: 230, y: 270 };
        let q = Point { x: 400, y: 180 };
        a.update(
            &[
                Input::Target(p),
                Input::Key(16),
                Input::Target(q),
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
    fn trajectory() {
        let mut a =
            Studio::new(Scene::parse(include_bytes!("../../../examples/bola.json")).unwrap())
                .unwrap();
        let start = Point { x: 230, y: 270 };
        let end = Point { x: 410, y: 120 };
        let frame = a.update(
            &[
                Input::Down(start),
                Input::Up,
                Input::Target(start),
                Input::Target(end),
                Input::Up,
            ],
            0,
        );
        assert_eq!(frame.path, Some((start, end)));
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
        a.selected = a.source.objects.iter().position(|o| o.id == "sol");
        let i = a.selected.unwrap();
        for (v, k) in [(100, 37), (3600000, 39)] {
            a.source.objects[i].motion.as_mut().unwrap().period_ms = v;
            a.handle(&Input::Key(k)).unwrap();
            assert_eq!(a.source.objects[i].motion.as_ref().unwrap().period_ms, v);
            assert!(a.undo.is_empty());
        }
    }
    fn demo() -> Studio {
        Studio::new(Scene::parse(DEMO).unwrap()).unwrap()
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
            Engine::new(Scene::parse(include_bytes!("../../../examples/lago.vplay")).unwrap())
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
        app.selected = app.source.objects.iter().position(|o| o.id == "sol");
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
                o.id = "sol".into()
            } else {
                o.pos.x = 12000
            }
            assert!(load(&s).is_err());
        }
    }
}
