use std::collections::{HashMap, HashSet};
use vetorim_assets::Palette;
use vetorim_core::{Affine, Id, Point};
use vetorim_display::{Sprite, Stage};
use vetorim_events::Click;
use vetorim_format::{Scene, rgb};
use vetorim_timeline::Track;
use vetorim_vector::Figure;
use vetorim_vm::{Host, TransformField};

#[derive(Default, Clone, Copy, Debug)]
struct Offset {
    x: f64,
    y: f64,
}

impl Offset {
    fn pixels(self) -> Point {
        // Match JavaScript Math.round, including negative half ties.
        let pixel = |x: f64| {
            if x.fract() == -0.5 {
                x.ceil() as i32
            } else {
                x.round() as i32
            }
        };
        Point {
            x: pixel(self.x),
            y: pixel(self.y),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptValue<'a> {
    Text(&'a str),
    Boolean(bool),
    Int(i32),
}

/// Input flags are independent of visibility, hit testing and global playback state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputState<'a> {
    pub local_enabled: bool,
    pub blocked_by: Option<&'a str>,
    pub visible: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub rotation: f64,
    pub scale_x: f64,
    pub scale_y: f64,
}
impl From<&vetorim_format::Object> for Transform {
    fn from(o: &vetorim_format::Object) -> Self {
        Self {
            rotation: f64::from(o.angle),
            scale_x: f64::from(o.scale_x_percent) / 100.,
            scale_y: f64::from(o.scale_y_percent) / 100.,
        }
    }
}
impl Default for Transform {
    fn default() -> Self {
        Self {
            rotation: 0.,
            scale_x: 1.,
            scale_y: 1.,
        }
    }
}

pub struct Engine {
    poses: Vec<Vec<vetorim_core::ClosedPath>>,
    transforms: Vec<Transform>,
    scene: std::sync::Arc<Scene>,
    timed: std::sync::Arc<[usize]>,
    stage: Stage,
    targets: usize,
    collected: HashSet<Id>,
    disabled: HashSet<Id>,
    hidden: HashSet<Id>,
    shown: Vec<bool>,
    alpha: Vec<f64>,
    offsets: Vec<Offset>,
    elapsed: u64,
    texts: std::collections::BTreeMap<String, String>,
    numbers: std::collections::BTreeMap<String, f64>,
    counters: std::collections::BTreeMap<String, i32>,
    public_counters: std::collections::BTreeSet<String>,
    flags: std::collections::BTreeMap<String, bool>,
    tracks: HashMap<Id, Track>,
    palette: Palette,
    gradients: Vec<Option<vetorim_core::Gradient<u32>>>,
    pub background: u32,
}
impl Engine {
    pub fn new(scene: Scene) -> Result<Self, String> {
        let poses = scene.validated_poses()?;
        let mut tracks = HashMap::new();
        let mut palette = Palette::default();
        let mut gradients = Vec::with_capacity(scene.objects.len());
        for o in &scene.objects {
            palette.insert(o.id.clone(), rgb(&o.color)?);
            gradients.push(match &o.gradient {
                Some(fill) => Some(vetorim_core::Gradient {
                    axis: fill.axis,
                    end: rgb(&fill.end)?,
                }),
                None => None,
            });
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
            poses,
            flags: scene.controller_flags()?,
            texts: scene.controller_texts()?,
            numbers: scene.controller_numbers()?,
            counters: scene.controller_counters()?,
            public_counters: scene
                .objects
                .iter()
                .filter_map(|o| o.code.as_ref())
                .flat_map(|p| p.counters())
                .filter(|c| c.public)
                .map(|c| c.name.clone())
                .collect(),
            stage: Stage::new(scene.parent_indices()?)?,
            targets: scene.collectible_count(),
            collected: HashSet::new(),
            disabled: HashSet::new(),
            hidden: HashSet::new(),
            shown: vec![true; scene.objects.len()],
            transforms: scene.objects.iter().map(Transform::from).collect(),
            alpha: scene
                .objects
                .iter()
                .map(|o| f64::from(o.opacity) / 100.)
                .collect(),
            offsets: vec![Offset::default(); scene.objects.len()],
            elapsed: 0,
            background: rgb(&scene.background)?,
            timed: scene
                .objects
                .iter()
                .enumerate()
                .filter_map(|(index, o)| o.code.as_ref()?.interval().map(|_| index))
                .collect(),
            scene: std::sync::Arc::new(scene),
            tracks,
            palette,
            gradients,
        })
    }
    /// Read-only preview data, ordered by type then field name.
    pub fn script_fields(&self) -> impl Iterator<Item = (&str, ScriptValue<'_>)> {
        self.flags
            .iter()
            .map(|(key, value)| (key.as_str(), ScriptValue::Boolean(*value)))
            .chain(
                self.counters
                    .iter()
                    .map(|(key, value)| (key.as_str(), ScriptValue::Int(*value))),
            )
            .chain(
                self.texts
                    .iter()
                    .map(|(key, value)| (key.as_str(), ScriptValue::Text(value))),
            )
    }
    pub fn elapsed_ms(&self) -> u64 {
        self.elapsed
    }
    pub fn collection_controls(&self) -> Option<vetorim_format::CollectionControls> {
        self.scene.collection_controls()
    }
    pub fn target_count(&self) -> usize {
        self.targets
    }
    fn required(&self) -> usize {
        self.scene.collection_goal.map_or(self.targets, usize::from)
    }
    pub fn won(&self) -> bool {
        self.required() > 0 && self.required() == self.collected.len()
    }
    /// Settle the previous time slice before accepting gameplay input.
    pub fn advance_before_input(&self) -> bool {
        !self.timed.is_empty() || self.scene.time_limit_ms.is_some()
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
        (self.collected.len(), self.required())
    }
    pub fn game_status(&self) -> Option<String> {
        let game = self.collection_status();
        if self.public_counters.is_empty() {
            return game;
        }
        let fields = self
            .public_counters
            .iter()
            .map(|name| format!("{name}: {}", self.counters[name]))
            .collect::<Vec<_>>()
            .join("   ");
        Some(match game {
            Some(label) => format!("{label}    •    {fields}"),
            None => format!("{fields}    •    R   Restart"),
        })
    }
    fn collection_status(&self) -> Option<String> {
        if self.targets == 0 {
            return None;
        }
        let objective = if self.required() < self.targets {
            format!("Collect any {} of {}", self.required(), self.targets)
        } else {
            "Collect all targets".to_owned()
        };
        if let Some(left) = self.remaining_ms() {
            let label = if self.timed_out() {
                "Time up!"
            } else if self.won() {
                "You win!"
            } else {
                objective.as_str()
            };
            return Some(format!(
                "{label}    {}/{}    •    {}.{:03} s left    •    R   Restart",
                self.collected.len(),
                self.required(),
                left / 1000,
                left % 1000
            ));
        }
        let label = if self.won() {
            "You win!"
        } else {
            objective.as_str()
        };
        Some(format!(
            "{label}    {}/{}    •    {}.{:02} s    •    R   Restart",
            self.collected.len(),
            self.required(),
            self.elapsed / 1000,
            (self.elapsed % 1000) / 10
        ))
    }
    pub fn restart(&mut self) {
        self.elapsed = 0;
        self.collected.clear();
        self.disabled.clear();
        self.hidden.clear();
        self.shown.fill(true);
        for (t, o) in self.transforms.iter_mut().zip(&self.scene.objects) {
            *t = Transform::from(o);
        }
        for (alpha, o) in self.alpha.iter_mut().zip(&self.scene.objects) {
            *alpha = f64::from(o.opacity) / 100.;
        }
        self.offsets.fill(Offset::default());
        for field in self
            .scene
            .objects
            .iter()
            .filter_map(|o| o.code.as_ref())
            .flat_map(|p| p.texts())
        {
            if let Some(value) = self.texts.get_mut(&field.name) {
                value.clone_from(&field.initial);
            }
        }
        for field in self
            .scene
            .objects
            .iter()
            .filter_map(|o| o.code.as_ref())
            .flat_map(|p| p.numbers())
        {
            if let Some(value) = self.numbers.get_mut(&field.name) {
                *value = field.initial.value();
            }
        }
        for field in self
            .scene
            .objects
            .iter()
            .filter_map(|o| o.code.as_ref())
            .flat_map(|p| p.counters())
        {
            if let Some(value) = self.counters.get_mut(&field.name) {
                *value = field.initial;
            }
        }
        for field in self
            .scene
            .objects
            .iter()
            .filter_map(|o| o.code.as_ref())
            .flat_map(|p| p.flags())
        {
            if let Some(value) = self.flags.get_mut(&field.name) {
                *value = field.initial;
            }
        }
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
        if self.timed.is_empty() {
            self.advance_tracks(ms);
            return;
        }
        let mut left = ms.min(u64::MAX - self.elapsed);
        {
            let scene = self.scene.clone();
            let listeners = self.timed.clone();
            for _ in 0..250 {
                let until = vetorim_format::FRAME_MS - self.elapsed % vetorim_format::FRAME_MS;
                if left < until {
                    break;
                }
                self.advance_tracks(until);
                left -= until;
                if self.finished() {
                    return;
                }
                for &index in listeners.iter() {
                    let code = scene.objects[index]
                        .code
                        .as_ref()
                        .expect("validated timed program");
                    let period = u64::from(code.interval().expect("validated interval"));
                    if self.elapsed.is_multiple_of(period) {
                        vetorim_vm::execute(self, code);
                    }
                }
            }
        }
        if left > 0 {
            self.advance_tracks(left);
        }
    }
    /// Sample one motion clock without ticking other layers, scripts or game time.
    pub fn seek_track(&mut self, index: usize, ms: u32) -> Result<(), String> {
        let object = self.scene.objects.get(index).ok_or("Unknown layer")?;
        let motion = object.motion.as_ref().ok_or("No motion track")?;
        if ms >= motion.period_ms {
            return Err("Time outside the motion cycle".into());
        }
        self.tracks
            .get_mut(&object.id)
            .ok_or("Missing track")?
            .elapsed = u64::from(ms);
        Ok(())
    }
    fn advance_tracks(&mut self, ms: u64) {
        self.elapsed = self.elapsed.saturating_add(ms);
        for o in &self.scene.objects {
            if let Some(m) = &o.motion {
                self.tracks.get_mut(&o.id).unwrap().advance(ms, m.period_ms)
            }
        }
    }
    fn base_position(&self, o: &vetorim_format::Object) -> Point {
        let delta = o
            .motion
            .as_ref()
            .map(|m| {
                self.tracks[&o.id].sample(m.delta, &m.waypoints, m.period_ms, &m.weights, m.easing)
            })
            .unwrap_or_default();
        o.pos.offset(delta)
    }
    pub fn transform(&self, id: &str) -> Option<Transform> {
        self.scene
            .objects
            .iter()
            .position(|o| o.id == id)
            .map(|i| self.transforms[i])
    }
    /// Replace one local transform atomically. Rejected values preserve the previous state.
    pub fn set_transform(&mut self, id: &str, t: Transform) -> bool {
        if Affine::local(Point::default(), t.rotation, t.scale_x, t.scale_y).is_none() {
            return false;
        }
        let Some(i) = self.scene.objects.iter().position(|o| o.id == id) else {
            return false;
        };
        self.transforms[i] = t;
        true
    }
    fn world(&self) -> Vec<Option<Affine>> {
        let mut matrices: Vec<_> = self
            .scene
            .objects
            .iter()
            .enumerate()
            .map(|(i, o)| {
                let t = self.transforms[i];
                let p = self.base_position(o).offset(self.offsets[i].pixels());
                let rotation = if let Some(m) = &o.motion
                    && !m.rotation_keys.is_empty()
                {
                    t.rotation % 360.
                        + self.tracks[&o.id].rotation_offset(m.period_ms, &m.rotation_keys)
                } else {
                    t.rotation
                };
                Affine::local(p, rotation, t.scale_x, t.scale_y)
            })
            .collect();
        self.stage.compose(&mut matrices);
        matrices
    }
    fn current_shape(&self, i: usize) -> vetorim_core::Shape {
        let o = &self.scene.objects[i];
        if let Some(m) = &o.motion
            && !self.poses[i].is_empty()
        {
            let step = self.tracks[&o.id].shape_step(m.period_ms);
            return vetorim_core::Shape::Path(self.poses[i][step].clone());
        }
        o.shape.clone()
    }
    fn hit(&self, i: usize, world: Option<Affine>, p: Point) -> bool {
        if !self.shown[i] {
            return false;
        }
        let Some(m) = world else { return false };
        let o = &self.scene.objects[i];
        let sprite = Sprite {
            pos: m.origin(),
            size: o.size,
            shape: self.current_shape(i),
        };
        if m.is_translation() {
            return sprite.contains(p);
        }
        m.unmap([f64::from(p.x), f64::from(p.y)])
            .is_some_and(|local| sprite.contains_local(local))
    }
    fn refresh_visibility(&mut self) {
        for (shown, o) in self.shown.iter_mut().zip(&self.scene.objects) {
            *shown = !self.hidden.contains(&o.id) && !self.collected.contains(&o.id);
        }
        self.stage.inherit_visibility(&mut self.shown);
    }
    pub fn visible(&self, id: &str) -> Option<bool> {
        self.scene
            .objects
            .iter()
            .position(|o| o.id == id)
            .map(|i| self.shown[i])
    }
    /// Unbound collection targets and world positions in paint order.
    pub fn unbound_collectibles(&self) -> Vec<(usize, Point)> {
        self.scene
            .objects
            .iter()
            .zip(self.world())
            .enumerate()
            .filter(|(i, (o, _))| {
                o.key.is_none()
                    && o.code.as_ref().is_some_and(vetorim_vm::is_collect)
                    && self.shown[*i]
            })
            .filter_map(|(i, (_, m))| Some((i, m?.origin())))
            .collect()
    }
    pub fn world_matrix(&self, index: usize) -> Option<Affine> {
        self.world().get(index).copied().flatten()
    }
    pub fn world_pos(&self, index: usize) -> Option<Point> {
        self.world().get(index)?.map(Affine::origin)
    }
    /// Stage coordinates for a scene object still in play, including offstage objects.
    pub fn active_position(&self, id: &str) -> Option<Point> {
        if self.collected.contains(id) {
            return None;
        }
        self.world_pos(self.scene.objects.iter().position(|o| o.id == id)?)
    }
    pub fn frame(&self) -> Vec<Figure> {
        let mut alpha = self.alpha.clone();
        for (local, o) in alpha.iter_mut().zip(&self.scene.objects) {
            if let Some(m) = &o.motion
                && !m.opacity_keys.is_empty()
            {
                *local *= self.tracks[&o.id].opacity_factor(m.period_ms, &m.opacity_keys);
            }
        }
        self.stage.inherit_alpha(&mut alpha);
        self.world()
            .into_iter()
            .zip(&self.scene.objects)
            .enumerate()
            .filter(|(i, _)| self.shown[*i])
            .filter_map(|(i, (m, o))| {
                let m = m?;
                m.bounds(o.size)?;
                Some(Figure {
                    transform: (!m.is_translation()).then_some(m),
                    alpha: (alpha[i] * 255.).round() as u8,
                    pos: m.origin(),
                    size: o.size,
                    shape: self.current_shape(i),
                    rgb: self.palette.color(&o.id),
                    gradient: self.gradients[i],
                })
            })
            .collect()
    }
    pub fn pick(&self, p: Point) -> Option<usize> {
        self.world()
            .into_iter()
            .enumerate()
            .rfind(|&(i, m)| self.hit(i, m, p))
            .map(|(i, _)| i)
    }
    /// Pick the next visible hit behind the selection, wrapping to the front.
    pub fn pick_next(&self, p: Point, selected: Option<usize>) -> Option<usize> {
        let world = self.world();
        let mut hits = (0..world.len()).rev().filter(|&i| self.hit(i, world[i], p));
        let front = hits.clone().next()?;
        if let Some(i) = selected
            && hits.any(|j| j == i)
        {
            return hits.next().or(Some(front));
        }
        Some(front)
    }

    /// Activate the bound object's own program, independent of pointer hit testing.
    fn input_blocker(&self, index: usize) -> Option<&str> {
        if self.disabled.is_empty() {
            return None;
        }
        self.stage
            .route(index)
            .map(|i| self.scene.objects[i].id.as_str())
            .find(|id| self.disabled.contains(*id))
    }
    pub fn input_state(&self, id: &str) -> Option<InputState<'_>> {
        let index = self.scene.objects.iter().position(|o| o.id == id)?;
        Some(InputState {
            local_enabled: !self.disabled.contains(id),
            blocked_by: self.input_blocker(index),
            visible: self.shown[index],
        })
    }
    pub fn press(&mut self, key: vetorim_core::Arrow) {
        if self.finished() {
            return;
        }
        if let Some(program) = self
            .scene
            .objects
            .iter()
            .enumerate()
            .find(|(i, o)| o.key == Some(key) && self.shown[*i] && self.input_blocker(*i).is_none())
            .and_then(|(_, o)| o.code.clone())
        {
            vetorim_vm::execute(self, &program);
        }
    }
    /// Resolve a listener from an already selected layer, before hit testing or execution.
    pub fn click_owner(&self, index: usize) -> Option<&vetorim_format::Object> {
        self.stage
            .route(index)
            .map(|i| &self.scene.objects[i])
            .find(|o| o.code.as_ref().is_some_and(|p| p.interval().is_none()))
    }

    pub fn click(&mut self, position: Point) {
        if self.finished() {
            return;
        }
        if let Some(i) = (Click { position }).dispatch(
            |p| self.pick(p).filter(|&i| self.input_blocker(i).is_none()),
            |idx| self.click_owner(idx).and_then(|o| o.code.clone()),
        ) {
            vetorim_vm::execute(self, &i)
        }
    }
}
impl Host for Engine {
    fn transform_value(&self, id: &str, field: TransformField) -> f64 {
        let t = self.transform(id).expect("validated transform target");
        match field {
            TransformField::Rotation => t.rotation,
            TransformField::ScaleX => t.scale_x,
            TransformField::ScaleY => t.scale_y,
        }
    }
    fn set_transform_value(&mut self, id: &str, field: TransformField, value: f64) {
        let Some(mut t) = self.transform(id) else {
            return;
        };
        match field {
            TransformField::Rotation => t.rotation = value,
            TransformField::ScaleX => t.scale_x = value,
            TransformField::ScaleY => t.scale_y = value,
        }
        self.set_transform(id, t);
    }
    fn text(&self, id: &str) -> &str {
        &self.texts[id]
    }
    fn set_text(&mut self, id: &str, value: String) {
        if let Some(dest) = self.texts.get_mut(id) {
            *dest = value;
        }
    }
    fn number(&self, id: &str) -> f64 {
        self.numbers[id]
    }
    fn set_number(&mut self, id: &str, value: f64) {
        if let Some(dest) = self.numbers.get_mut(id) {
            *dest = value;
        }
    }
    fn overlaps(&self, a: &str, b: &str) -> bool {
        let find = |id: &str| {
            self.scene
                .objects
                .iter()
                .position(|o| o.id == id)
                .filter(|&i| {
                    self.shown[i] && self.scene.objects[i].shape != vetorim_core::Shape::Group
                })
        };
        let (Some(i), Some(j)) = (find(a), find(b)) else {
            return false;
        };
        let world = self.world();
        let bounds = |i: usize| world[i]?.bounds(self.scene.objects[i].size);
        bounds(i).zip(bounds(j)).is_some_and(|(a, b)| a.overlaps(b))
    }
    fn alpha(&self, id: &str) -> f64 {
        self.alpha[self
            .scene
            .objects
            .iter()
            .position(|o| o.id == id)
            .expect("validated display object")]
    }
    fn set_alpha(&mut self, id: &str, value: f64) {
        if let Some(i) = self.scene.objects.iter().position(|o| o.id == id) {
            self.alpha[i] = value.clamp(0., 1.);
        }
    }
    fn coordinate(&self, id: &str, y: bool) -> f64 {
        let i = self
            .scene
            .objects
            .iter()
            .position(|o| o.id == id)
            .expect("validated display object");
        let base = self.base_position(&self.scene.objects[i]);
        let offset = self.offsets[i];
        if y {
            f64::from(base.y) + offset.y
        } else {
            f64::from(base.x) + offset.x
        }
    }
    fn set_coordinate(&mut self, id: &str, y: bool, value: f64) {
        if let Some(i) = self.scene.objects.iter().position(|o| o.id == id) {
            let base = self.base_position(&self.scene.objects[i]);
            let (dest, origin) = if y {
                (&mut self.offsets[i].y, base.y)
            } else {
                (&mut self.offsets[i].x, base.x)
            };
            *dest = (value - f64::from(origin)).clamp(-10000., 10000.);
        }
    }
    fn move_by(&mut self, id: &str, dx: i32, dy: i32) {
        if let Some(i) = self.scene.objects.iter().position(|o| o.id == id) {
            let p = &mut self.offsets[i];
            p.x = (p.x + f64::from(dx)).clamp(-10000., 10000.);
            p.y = (p.y + f64::from(dy)).clamp(-10000., 10000.);
        }
    }
    fn local_enabled(&self, id: &str) -> bool {
        !self.disabled.contains(id)
    }
    fn set_enabled(&mut self, id: &str, enabled: bool) {
        if enabled {
            self.disabled.remove(id);
        } else {
            self.disabled.insert(id.to_owned());
        }
    }
    fn local_visible(&self, id: &str) -> bool {
        !self.hidden.contains(id)
    }
    fn set_visible(&mut self, id: &str, visible: bool) {
        let changed = if visible {
            self.hidden.remove(id)
        } else {
            self.hidden.insert(id.to_owned())
        };
        if changed {
            self.refresh_visibility();
        }
    }
    fn counter(&self, id: &str) -> i32 {
        self.counters[id]
    }
    fn set_counter(&mut self, id: &str, value: i32) {
        if let Some(field) = self.counters.get_mut(id) {
            *field = value;
        }
    }
    fn flag(&self, id: &str) -> bool {
        self.flags[id]
    }
    fn set_flag(&mut self, id: &str, value: bool) {
        if let Some(field) = self.flags.get_mut(id) {
            *field = value;
        }
    }
    fn collect(&mut self, id: &str) {
        self.collected.insert(id.to_owned());
        self.refresh_visibility();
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

#[test]
fn transformed_stage_interaction() {
    let mut engine=Engine::new(Scene::parse(br##"{"version":1,"background":"#ffffff","objects":[
 {"id":"root","shape":"rect","pos":{"x":100,"y":100},"size":{"x":10,"y":10},"color":"#000000"},
 {"id":"child","parent":"root","shape":"ellipse","pos":{"x":20,"y":0},"size":{"x":10,"y":6},"color":"#ff0000"},
 {"id":"target","shape":"rect","pos":{"x":94,"y":145},"size":{"x":2,"y":2},"color":"#0000ff"}
 ]}"##).unwrap()).unwrap();
    let turn = Transform {
        rotation: 90.,
        scale_x: 2.,
        scale_y: 1.,
    };
    assert!(!engine.overlaps("child", "target"));
    assert_eq!(engine.pick(Point { x: 125, y: 103 }), Some(1));
    assert!(engine.set_transform("root", turn));
    assert_eq!(engine.world_pos(1), Some(Point { x: 100, y: 140 }));
    assert_eq!(engine.pick(Point { x: 125, y: 103 }), None);
    assert_eq!(engine.pick(Point { x: 97, y: 150 }), Some(1));
    assert_eq!(engine.pick(Point { x: 100, y: 140 }), None);
    assert_eq!(engine.pick_next(Point { x: 95, y: 146 }, Some(2)), Some(1));
    assert!(engine.overlaps("child", "target"));
    assert_eq!(
        engine.frame()[1].transform.unwrap().map([5., 3.]),
        [97., 150.]
    );
    for scale in [f64::NAN, f64::INFINITY, 1025.] {
        assert!(!engine.set_transform(
            "root",
            Transform {
                scale_x: scale,
                ..turn
            }
        ));
        assert_eq!(engine.transform("root"), Some(turn));
    }
    assert!(!engine.set_transform("unknown", turn));
    assert!(engine.set_transform(
        "root",
        Transform {
            scale_x: -2.,
            ..turn
        }
    ));
    assert_eq!(engine.pick(Point { x: 97, y: 50 }), Some(1));
    assert!(!engine.overlaps("child", "target"));
    assert!(engine.set_transform(
        "root",
        Transform {
            scale_x: 0.,
            ..turn
        }
    ));
    assert_eq!(engine.world_pos(0), Some(Point { x: 100, y: 100 }));
    assert_eq!(engine.world_pos(1), None);
    assert_eq!(engine.frame().len(), 1);
    assert_eq!(engine.pick(Point { x: 97, y: 50 }), None);
    engine.restart();
    assert_eq!(engine.frame().len(), 3);
    assert!(engine.frame().iter().all(|f| f.transform.is_none()));
    assert_eq!(engine.world_pos(1), Some(Point { x: 120, y: 100 }));
}

#[test]
fn nested_groups_pass_transforms_but_have_no_contact_surface() {
    let mut engine =
        Engine::new(Scene::parse(include_bytes!("../../../examples/lamps.json")).unwrap()).unwrap();
    assert_eq!(engine.frame().len(), 6);
    assert_eq!(engine.pick(Point { x: 350, y: 240 }), Some(0));
    assert_eq!(engine.pick_next(Point { x: 240, y: 240 }, Some(2)), Some(0));
    assert!(!engine.overlaps("spare", "rack"));
    assert!(!engine.overlaps("panel", "rack"));
    assert!(engine.overlaps("panel", "amber"));
    assert!(engine.set_transform(
        "rack",
        Transform {
            rotation: 90.,
            scale_x: 1.,
            scale_y: 0.5
        }
    ));
    assert_eq!(engine.world_pos(4), Some(Point { x: 200, y: 400 }));
    assert_eq!(engine.pick(Point { x: 170, y: 440 }), Some(4));
    assert_eq!(engine.pick(Point { x: 170, y: 340 }), Some(0));
    let frame = engine.frame();
    assert_eq!(frame[4].alpha, 102);
    assert_eq!(frame[4].transform.unwrap().map([40., 60.]), [170., 440.]);
}
