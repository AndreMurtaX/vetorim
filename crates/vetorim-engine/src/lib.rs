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

struct Video {
    root: usize,
    frames: Vec<usize>,
    frame_ms: u64,
    time: u64,
    playing: bool,
}
impl Video {
    fn current(&self) -> usize {
        (self.time / self.frame_ms) as usize
    }
}
pub struct Engine {
    videos: Vec<Video>,
    // One output channel. The last command in an update wins.
    sound_command: Option<Option<usize>>,
    input_values: HashMap<Id, String>,
    focus: Option<usize>,
    slider_values: HashMap<Id, u8>,
    slider_capture: Option<usize>,
    scene_owners: Vec<Option<usize>>,
    labels: HashMap<String, vetorim_format::Lettering>,
    active_scene: usize,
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
    group_tracks: HashMap<Id, Vec<usize>>,
    palette: Palette,
    gradients: Vec<Option<vetorim_core::Gradient<u32>>>,
    pub background: u32,
}
impl Engine {
    pub fn new(scene: Scene) -> Result<Self, String> {
        let poses = scene.validated_poses()?;
        let parents = scene.parent_indices()?;
        let mut group_tracks: HashMap<Id, Vec<usize>> = HashMap::new();
        for (i, o) in scene.objects.iter().enumerate() {
            if o.motion.is_none() {
                continue;
            }
            let mut current = Some(i);
            while let Some(n) = current {
                let ancestor = &scene.objects[n];
                if ancestor.shape == vetorim_format::Shape::Group {
                    group_tracks.entry(ancestor.id.clone()).or_default().push(i);
                }
                current = parents[n];
            }
        }
        let scene_owners: Vec<_> = (0..scene.objects.len())
            .map(|mut i| {
                if scene.scene_groups.is_empty() {
                    return None;
                }
                while let Some(p) = parents[i] {
                    i = p;
                }
                scene
                    .scene_groups
                    .iter()
                    .position(|id| id == &scene.objects[i].id)
            })
            .collect();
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
        let videos = scene
            .objects
            .iter()
            .enumerate()
            .filter_map(|(root, o)| {
                Some(Video {
                    root,
                    frame_ms: u64::from(o.video_frame_ms?),
                    frames: parents
                        .iter()
                        .enumerate()
                        .filter_map(|(i, p)| (*p == Some(root)).then_some(i))
                        .collect(),
                    time: 0,
                    playing: false,
                })
            })
            .collect();
        let mut engine = Self {
            videos,
            sound_command: Some(None),
            input_values: HashMap::new(),
            focus: None,
            slider_values: HashMap::new(),
            slider_capture: None,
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
            group_tracks,
            stage: Stage::new(parents)?,
            targets: scene.collectible_count(),
            collected: HashSet::new(),
            disabled: HashSet::new(),
            hidden: HashSet::new(),
            shown: scene_owners
                .iter()
                .map(|owner| owner.is_none_or(|v| v == 0))
                .collect(),
            scene_owners,
            labels: HashMap::new(),
            active_scene: 0,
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
                .filter_map(|(index, o)| o.code.as_ref()?.is_timed().then_some(index))
                .collect(),
            scene: std::sync::Arc::new(scene),
            tracks,
            palette,
            gradients,
        };
        engine.reset_choices();
        engine.refresh_visibility();
        Ok(engine)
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
    /// Scene labels follow drawing order, including cues at the same instant.
    pub fn frame_labels(&self) -> impl Iterator<Item = (u64, &str)> {
        self.timed.iter().filter_map(|&i| {
            let p = self.scene.objects[i].code.as_ref()?;
            Some((p.frame_time()?, p.frame_label()?))
        })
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
        !self.videos.is_empty() || !self.timed.is_empty() || self.scene.time_limit_ms.is_some()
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
    fn reset_choices(&mut self) {
        self.hidden.extend(self.scene.combo_lists.iter().cloned());
        for group in &self.scene.radio_groups {
            self.hidden.extend(group.iter().skip(1).cloned());
        }
    }
    /// Drain the pending output. An empty slice requests silence.
    pub fn take_sound(&mut self) -> Option<&[u8]> {
        self.sound_command
            .take()
            .map(|index| index.map_or(&[][..], |i| self.scene.objects[i].pcm8.as_slice()))
    }
    pub fn restart(&mut self) {
        for video in &mut self.videos {
            video.playing = false;
            video.time = 0;
        }
        self.sound_command = Some(None);
        self.elapsed = 0;
        self.collected.clear();
        self.disabled.clear();
        self.hidden.clear();
        self.reset_choices();
        self.input_values.clear();
        self.focus = None;
        self.slider_values.clear();
        self.slider_capture = None;
        self.labels.clear();
        self.active_scene = 0;
        self.refresh_visibility();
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
            // Keep the periodic catch-up cap but never skip a one-shot cue.
            for tick in 0..250 + listeners.len() {
                let until = if tick < 250 {
                    vetorim_format::FRAME_MS - self.elapsed % vetorim_format::FRAME_MS
                } else {
                    let Some(next) = listeners
                        .iter()
                        .filter_map(|&i| scene.objects[i].code.as_ref()?.frame_time())
                        .filter(|&t| t > self.elapsed)
                        .min()
                    else {
                        break;
                    };
                    next - self.elapsed
                };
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
                    if code.frame_time() == Some(self.elapsed)
                        || (tick < 250
                            && code
                                .interval()
                                .is_some_and(|p| self.elapsed.is_multiple_of(p.into())))
                    {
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
        let mut changed = false;
        for video in &mut self.videos {
            if video.playing && self.scene_owners[video.root].is_none_or(|n| n == self.active_scene)
            {
                let old = video.current();
                let period = video.frame_ms * video.frames.len() as u64;
                video.time = (video.time + ms % period) % period;
                changed |= old != video.current();
            }
        }
        if changed {
            self.refresh_visibility();
        }
        for (o, owner) in self.scene.objects.iter().zip(&self.scene_owners) {
            if let Some(m) = &o.motion
                && owner.is_none_or(|n| n == self.active_scene)
            {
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
        if let Some(text) = self.labels.get(&o.id) {
            return vetorim_core::Shape::Text(text.clone());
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
        for ((shown, o), owner) in self
            .shown
            .iter_mut()
            .zip(&self.scene.objects)
            .zip(&self.scene_owners)
        {
            *shown = owner.is_none_or(|n| n == self.active_scene)
                && !self.hidden.contains(&o.id)
                && !self.collected.contains(&o.id);
        }
        for video in &self.videos {
            for (n, &i) in video.frames.iter().enumerate() {
                self.shown[i] &= n == video.current();
            }
        }
        self.stage.inherit_visibility(&mut self.shown);
        self.check_focus();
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
        self.indexed_frame().map(|(_, figure)| figure).collect()
    }
    /// Retain source layer indices even when preceding layers are hidden.
    pub fn indexed_frame(&self) -> impl Iterator<Item = (usize, Figure)> + '_ {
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
            .filter_map(move |(i, (m, o))| {
                let m = m?;
                m.bounds(o.size)?;
                Some((
                    i,
                    Figure {
                        transform: (!m.is_translation()).then_some(m),
                        alpha: (alpha[i] * 255.).round() as u8,
                        pos: m.origin(),
                        size: o.size,
                        shape: self.current_shape(i),
                        rgb: self.palette.color(&o.id),
                        gradient: self.gradients[i],
                    },
                ))
            })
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
            .find(|o| o.code.as_ref().is_some_and(|p| !p.is_timed()))
    }

    pub fn release_slider(&mut self) {
        self.slider_capture = None;
    }
    pub fn drag_slider(&mut self, position: Point) {
        let Some(i) = self.slider_capture else {
            return;
        };
        if self.finished() || !self.shown[i] || self.input_blocker(i).is_some() {
            self.release_slider();
            return;
        }
        if self.position_slider(i, position)
            && let Some(program) = self.scene.objects[i].code.clone()
        {
            vetorim_vm::execute(self, &program);
        }
    }
    fn position_slider(&mut self, i: usize, p: Point) -> bool {
        let Some([x, _]) = self
            .world_matrix(i)
            .and_then(|m| m.unmap([p.x.into(), p.y.into()]))
        else {
            return false;
        };
        let track = &self.scene.objects[i];
        let Some([_, thumb]) = self.scene.sliders.iter().find(|[id, _]| *id == track.id) else {
            return false;
        };
        let knob = self.scene.objects.iter().find(|o| o.id == *thumb).unwrap();
        let width = f64::from(knob.size.x);
        let value = ((x - width / 2.) * 100. / (f64::from(track.size.x) - width))
            .round()
            .clamp(0., 100.) as u8;
        let id = track.id.clone();
        let changed = self.slider(&id) != value;
        self.set_slider(&id, value);
        changed
    }
    pub fn editing_text(&self) -> bool {
        self.focus.is_some()
    }
    fn check_focus(&mut self) {
        if let Some(i) = self.focus
            && (!self.shown[i] || self.input_blocker(i).is_some())
        {
            self.blur_text();
        }
    }
    fn update_caption(&mut self, i: usize) {
        let id = &self.scene.objects[i].id;
        let Some([_, label]) = self.scene.text_inputs.iter().find(|[name, _]| name == id) else {
            return;
        };
        let mut value = self.input_text(id);
        if self.focus == Some(i) {
            value.push('+');
        } else if value.trim().is_empty() {
            value.push('-');
        }
        self.labels.insert(
            label.clone(),
            vetorim_format::Lettering::try_from(value).expect("bounded input alphabet"),
        );
    }
    fn blur_text(&mut self) {
        if let Some(i) = self.focus.take() {
            self.update_caption(i);
        }
    }
    /// Consume stage shortcuts while editing a single-line field.
    pub fn input_key(&mut self, key: u32) -> bool {
        let Some(i) = self.focus else {
            return false;
        };
        if self.finished() {
            self.blur_text();
            return false;
        }
        match key {
            13 | 27 => {
                self.blur_text();
                if key == 13
                    && let Some(program) = self.scene.objects[i].code.clone()
                {
                    vetorim_vm::execute(self, &program);
                }
            }
            8 | 32 | 48..=57 | 65..=90 => {
                let value = self
                    .input_values
                    .entry(self.scene.objects[i].id.clone())
                    .or_default();
                if key == 8 {
                    value.pop();
                } else if value.len() < 12 {
                    value.push(key as u8 as char);
                }
                self.update_caption(i);
            }
            _ => {}
        }
        true
    }
    pub fn click(&mut self, position: Point) {
        self.blur_text();
        self.release_slider();
        if self.finished() {
            return;
        }
        if let Some((field, slider, program)) = (Click { position }).dispatch(
            |p| self.pick(p).filter(|&i| self.input_blocker(i).is_none()),
            |idx| {
                let owner = self.click_owner(idx)?;
                let slider = self
                    .scene
                    .sliders
                    .iter()
                    .any(|[id, _]| *id == owner.id)
                    .then(|| {
                        self.scene
                            .objects
                            .iter()
                            .position(|o| o.id == owner.id)
                            .unwrap()
                    });
                let field = self
                    .scene
                    .text_inputs
                    .iter()
                    .any(|[id, _]| *id == owner.id)
                    .then(|| {
                        self.scene
                            .objects
                            .iter()
                            .position(|o| o.id == owner.id)
                            .unwrap()
                    });
                Some((field, slider, owner.code.clone()?))
            },
        ) {
            if let Some(i) = field {
                self.focus = Some(i);
                self.update_caption(i);
                return;
            }
            if let Some(idx) = slider {
                self.slider_capture = Some(idx);
                self.position_slider(idx, position);
            }
            vetorim_vm::execute(self, &program)
        }
    }
}
impl Host for Engine {
    fn input_text(&self, id: &str) -> String {
        self.input_values.get(id).cloned().unwrap_or_default()
    }
    fn slider(&self, id: &str) -> u8 {
        self.slider_values.get(id).copied().unwrap_or_default()
    }
    fn set_slider(&mut self, id: &str, value: u8) {
        if let Some([_, thumb]) = self.scene.sliders.iter().find(|[name, _]| name == id) {
            let track = self.scene.objects.iter().find(|o| o.id == id).unwrap();
            let idx = self
                .scene
                .objects
                .iter()
                .position(|o| o.id == *thumb)
                .unwrap();
            let travel = track.size.x - self.scene.objects[idx].size.x;
            self.offsets[idx].x = (f64::from(travel) * f64::from(value) / 100.).round();
            self.slider_values.insert(id.into(), value);
        }
    }
    fn select_choice(&mut self, id: &str) {
        if let Some(group) = self
            .scene
            .radio_groups
            .iter()
            .find(|g| g.iter().any(|v| v == id))
        {
            for mark in group {
                if mark == id {
                    self.hidden.remove(mark);
                } else {
                    self.hidden.insert(mark.clone());
                }
            }
            self.refresh_visibility();
        }
    }
    fn set_label(&mut self, id: &str, value: &str) {
        if let Ok(text) = vetorim_format::Lettering::try_from(value.to_owned()) {
            self.labels.insert(id.to_owned(), text);
        }
    }
    fn activate_scene(&mut self, id: &str) {
        if let Some(n) = self.scene.scene_groups.iter().position(|v| v == id) {
            self.active_scene = n;
            self.refresh_visibility();
        }
    }
    fn video(&mut self, id: &str, action: vetorim_vm::TreeAction) {
        use vetorim_vm::TreeAction;
        if let Some(video) = self
            .videos
            .iter_mut()
            .find(|video| self.scene.objects[video.root].id == id)
        {
            match action {
                TreeAction::Play => video.playing = true,
                TreeAction::Pause => video.playing = false,
                TreeAction::Reset => {
                    video.playing = false;
                    video.time = 0;
                    self.refresh_visibility();
                }
            }
        }
    }
    fn sound(&mut self, id: &str, start: bool) {
        self.sound_command = Some(if start {
            self.scene.objects.iter().position(|o| o.id == id)
        } else {
            None
        });
    }
    fn control_tree(&mut self, id: &str, action: vetorim_vm::TreeAction) {
        use vetorim_vm::TreeAction;
        if let Some(indices) = self.group_tracks.get(id) {
            for &i in indices {
                if let Some(track) = self.tracks.get_mut(&self.scene.objects[i].id) {
                    match action {
                        TreeAction::Play => track.running = true,
                        TreeAction::Pause => track.running = false,
                        TreeAction::Reset => *track = Track::default(),
                    }
                }
            }
        }
    }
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
            self.check_focus();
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
fn indexed_frame_retains_hidden_layer_gaps() {
    let mut engine = Engine::new(
        Scene::parse(
            br##"{"version":1,"background":"#ffffff","objects":[
 {"id":"a","shape":"rect","pos":{"x":0,"y":0},"size":{"x":10,"y":10},"color":"#000000"},
 {"id":"b","shape":"rect","pos":{"x":0,"y":0},"size":{"x":20,"y":20},"color":"#112233"}
 ]}"##,
        )
        .unwrap(),
    )
    .unwrap();
    engine.set_visible("a", false);
    let indexed: Vec<_> = engine.indexed_frame().collect();
    assert_eq!(indexed.len(), 1);
    assert_eq!(indexed[0].0, 1);
    assert_eq!(indexed[0].1.rgb, 0x112233);
    assert!(indexed[0].1 == engine.frame()[0]);
    engine.set_visible("a", true);
    assert_eq!(
        engine.indexed_frame().map(|(i, _)| i).collect::<Vec<_>>(),
        [0, 1]
    );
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
