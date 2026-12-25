use std::collections::{HashMap, HashSet};
use vetorim_assets::Palette;
use vetorim_core::{Id, Point};
use vetorim_display::{Sprite, Stage, pick};
use vetorim_events::Click;
use vetorim_format::{Scene, rgb};
use vetorim_timeline::Track;
use vetorim_vector::Figure;
use vetorim_vm::Host;
use vetorim_vm::is_collect;
pub struct Engine {
    scene: Scene,
    stage: Stage,
    targets: usize,
    collected: HashSet<Id>,
    elapsed: u64,
    tracks: HashMap<Id, Track>,
    palette: Palette,
    pub background: u32,
}
impl Engine {
    pub fn new(scene: Scene) -> Result<Self, String> {
        scene.validate()?;
        let mut tracks = HashMap::new();
        let mut palette = Palette::default();
        for o in &scene.objects {
            palette.insert(o.id.clone(), rgb(&o.color)?);
            if let Some(m) = &o.motion {
                tracks.insert(
                    o.id.clone(),
                    Track {
                        running: m.playing,
                        reversed: false,
                        elapsed: 0,
                    },
                );
            }
        }
        Ok(Self {
            stage: Stage::new(scene.parent_indices()?)?,
            targets: scene
                .objects
                .iter()
                .filter(|o| o.code.as_ref().is_some_and(is_collect))
                .count(),
            collected: HashSet::new(),
            elapsed: 0,
            background: rgb(&scene.background)?,
            scene,
            tracks,
            palette,
        })
    }
    pub fn elapsed_ms(&self) -> u64 {
        self.elapsed
    }
    pub fn won(&self) -> bool {
        self.targets > 0 && self.targets == self.collected.len()
    }
    pub fn remaining_ms(&self) -> Option<u64> {
        self.scene
            .time_limit_ms
            .map(|limit| u64::from(limit).saturating_sub(self.elapsed))
    }
    pub fn timed_out(&self) -> bool {
        self.remaining_ms() == Some(0)
    }
    pub fn finished(&self) -> bool {
        self.won() || self.timed_out()
    }
    pub fn score(&self) -> (usize, usize) {
        (self.collected.len(), self.targets)
    }
    pub fn game_status(&self) -> Option<String> {
        if self.targets == 0 {
            return None;
        }
        if let Some(left) = self.remaining_ms() {
            let label = if self.timed_out() {
                "Time up!"
            } else if self.won() {
                "You win!"
            } else {
                "Collect all targets"
            };
            return Some(format!(
                "{label}    {}/{}    •    {}.{:03} s left    •    R   Restart",
                self.collected.len(),
                self.targets,
                left / 1000,
                left % 1000
            ));
        }
        let label = if self.won() {
            "You win!"
        } else {
            "Collect all targets"
        };
        Some(format!(
            "{label}    {}/{}    •    {}.{:02} s    •    R   Restart",
            self.collected.len(),
            self.targets,
            self.elapsed / 1000,
            (self.elapsed % 1000) / 10
        ))
    }
    pub fn restart(&mut self) {
        self.elapsed = 0;
        self.collected.clear();
        for o in &self.scene.objects {
            if let Some(m) = &o.motion
                && let Some(t) = self.tracks.get_mut(&o.id)
            {
                t.elapsed = 0;
                t.running = m.playing;
                t.reversed = false;
            }
        }
    }
    pub fn advance(&mut self, ms: u64) {
        if self.finished() {
            return;
        }
        let ms = self
            .remaining_ms()
            .map_or(ms, |remaining| remaining.min(ms));
        self.elapsed = self.elapsed.saturating_add(ms);
        for o in &self.scene.objects {
            if let Some(m) = &o.motion {
                self.tracks.get_mut(&o.id).unwrap().advance(ms, m.period_ms)
            }
        }
    }
    fn sprites(&self) -> Vec<Sprite> {
        let mut sprites: Vec<_> = self
            .scene
            .objects
            .iter()
            .map(|o| {
                let delta = o
                    .motion
                    .as_ref()
                    .map(|m| {
                        self.tracks[&o.id].sample(
                            m.delta,
                            &m.waypoints,
                            m.period_ms,
                            &m.weights,
                            m.easing,
                        )
                    })
                    .unwrap_or_default();
                Sprite {
                    pos: o.pos.offset(delta),
                    size: o.size,
                    shape: o.shape,
                }
            })
            .collect();
        self.stage.to_world(&mut sprites);
        sprites
    }
    pub fn world_pos(&self, index: usize) -> Option<Point> {
        self.sprites().get(index).map(|s| s.pos)
    }
    /// Stage coordinates for a scene object still in play, including offstage objects.
    pub fn active_position(&self, id: &str) -> Option<Point> {
        if self.collected.contains(id) {
            return None;
        }
        self.world_pos(self.scene.objects.iter().position(|o| o.id == id)?)
    }
    pub fn frame(&self) -> Vec<Figure> {
        self.sprites()
            .into_iter()
            .zip(&self.scene.objects)
            .filter(|(_, o)| !self.collected.contains(&o.id))
            .map(|(s, o)| Figure {
                pos: s.pos,
                size: s.size,
                shape: s.shape,
                rgb: self.palette.color(&o.id),
            })
            .collect()
    }
    pub fn pick(&self, p: Point) -> Option<usize> {
        let sprites = self.sprites();
        if self.collected.is_empty() {
            return pick(&sprites, p);
        }
        sprites
            .iter()
            .zip(&self.scene.objects)
            .rposition(|(s, o)| !self.collected.contains(&o.id) && s.contains(p))
    }
    /// Activate the bound object's own program, independent of pointer hit testing.
    pub fn press(&mut self, key: vetorim_core::Arrow) {
        if self.finished() {
            return;
        }
        if let Some(program) = self
            .scene
            .objects
            .iter()
            .find(|o| o.key == Some(key) && !self.collected.contains(&o.id))
            .and_then(|o| o.code.clone())
        {
            vetorim_vm::execute(self, &program);
        }
    }
    pub fn click(&mut self, position: Point) {
        if self.finished() {
            return;
        }
        if let Some(i) = (Click { position }).dispatch(
            |p| self.pick(p),
            |idx| {
                self.stage
                    .route(idx)
                    .find_map(|node| self.scene.objects[node].code.clone())
            },
        ) {
            vetorim_vm::execute(self, &i)
        }
    }
}
impl Host for Engine {
    fn collect(&mut self, id: &str) {
        self.collected.insert(id.to_owned());
    }
    fn running(&self, id: &str) -> bool {
        self.tracks[id].running
    }
    fn set_running(&mut self, id: &str, running: bool) {
        if let Some(t) = self.tracks.get_mut(id) {
            t.running = running
        }
    }
    fn reverse(&mut self, id: &str) {
        if let Some(track) = self.tracks.get_mut(id) {
            track.reversed = !track.reversed;
        }
    }
    fn reset(&mut self, id: &str) {
        if let Some(t) = self.tracks.get_mut(id) {
            t.elapsed = 0;
            t.reversed = false;
            t.running = false
        }
    }
}
