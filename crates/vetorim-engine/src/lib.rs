use std::collections::HashMap;
use vetorim_assets::Palette;
use vetorim_core::{Id, Point};
use vetorim_display::{Sprite, pick};
use vetorim_events::Click;
use vetorim_format::{Scene, rgb};
use vetorim_timeline::Track;
use vetorim_vector::Figure;
use vetorim_vm::Host;
pub struct Engine {
    scene: Scene,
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
                        elapsed: 0,
                    },
                );
            }
        }
        Ok(Self {
            background: rgb(&scene.background)?,
            scene,
            tracks,
            palette,
        })
    }
    pub fn advance(&mut self, ms: u64) {
        for o in &self.scene.objects {
            if let Some(m) = &o.motion {
                self.tracks.get_mut(&o.id).unwrap().advance(ms, m.period_ms)
            }
        }
    }
    fn sprites(&self) -> Vec<Sprite> {
        self.scene
            .objects
            .iter()
            .map(|o| {
                let delta = o
                    .motion
                    .as_ref()
                    .map(|m| self.tracks[&o.id].offset(m.delta, m.period_ms))
                    .unwrap_or_default();
                Sprite {
                    pos: o.pos.offset(delta),
                    size: o.size,
                    shape: o.shape,
                }
            })
            .collect()
    }
    pub fn frame(&self) -> Vec<Figure> {
        self.sprites()
            .into_iter()
            .zip(&self.scene.objects)
            .map(|(s, o)| Figure {
                pos: s.pos,
                size: s.size,
                shape: s.shape,
                rgb: self.palette.color(&o.id),
            })
            .collect()
    }
    pub fn pick(&self, p: Point) -> Option<usize> {
        pick(&self.sprites(), p)
    }
    pub fn click(&mut self, position: Point) {
        if let Some(i) = (Click { position })
            .dispatch(|p| self.pick(p), |idx| self.scene.objects[idx].code.clone())
        {
            vetorim_vm::execute(self, &i)
        }
    }
}
impl Host for Engine {
    fn running(&self, id: &str) -> bool {
        self.tracks[id].running
    }
    fn set_running(&mut self, id: &str, running: bool) {
        if let Some(t) = self.tracks.get_mut(id) {
            t.running = running
        }
    }
    fn reset(&mut self, id: &str) {
        if let Some(t) = self.tracks.get_mut(id) {
            t.elapsed = 0;
            t.running = false
        }
    }
}
