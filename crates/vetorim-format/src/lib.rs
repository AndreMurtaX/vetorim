pub mod web;

/// Resolve an explicit scripted project. Ordinary drawing inputs never auto-load a script.
pub fn project_files(path: &Path) -> Result<Option<[std::path::PathBuf; 2]>, String> {
    project_files_with(path, link_count)
}

#[cfg(unix)]
fn link_count(_: &Path, meta: &std::fs::Metadata) -> Result<u64, String> {
    Ok(std::os::unix::fs::MetadataExt::nlink(meta))
}
#[cfg(not(any(unix, windows)))]
fn link_count(_: &Path, _: &std::fs::Metadata) -> Result<u64, String> {
    Err("Project link checks unavailable".into())
}
#[cfg(windows)]
fn link_count(path: &Path, _: &std::fs::Metadata) -> Result<u64, String> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: file owns a live handle and info is writable for the duration of the call.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(u64::from(info.nNumberOfLinks))
}

fn project_files_with(
    path: &Path,
    count: impl Fn(&Path, &std::fs::Metadata) -> Result<u64, String>,
) -> Result<Option<[std::path::PathBuf; 2]>, String> {
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("vproj"))
    {
        return Ok(None);
    }
    let check = |path: &Path, directory: bool| -> Result<(), String> {
        let meta =
            std::fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if meta.file_attributes() & 0x400 != 0 {
                return Err(format!("Project reparse point: {}", path.display()));
            }
        }
        if !(if directory {
            meta.is_dir()
        } else {
            meta.is_file()
        }) {
            return Err(format!("Invalid project entry: {}", path.display()));
        }
        if !directory && count(path, &meta)? != 1 {
            return Err(format!("Hard-linked project member: {}", path.display()));
        }
        Ok(())
    };
    // Remove a trailing separator before checking the directory entry itself.
    let path: std::path::PathBuf = path.components().collect();
    check(&path, true)?;
    let members = [path.join("scene.json"), path.join("controller.vts")];
    for file in &members {
        check(file, false)?;
    }
    Ok(Some(members))
}

#[test]
fn linked_members_rejected_before_resolving_project() {
    let folder = std::env::temp_dir().join(format!("vetorim-links-{}.vproj", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let names = ["scene.json", "controller.vts"];
    for name in names {
        File::create_new(folder.join(name)).unwrap();
    }
    for name in names {
        let result = project_files_with(&folder, |path, _| {
            Ok(if path.ends_with(name) { 2 } else { 1 })
        });
        assert!(result.unwrap_err().contains(name));
    }
    for name in names {
        std::fs::remove_file(folder.join(name)).unwrap();
    }
    std::fs::remove_dir(folder).unwrap();
}

use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::File,
    io::{Read, Write},
    path::Path,
};
use vetorim_bytecode::{Op, Program};
pub const FRAME_MS: u64 = Program::FRAME_MS as u64;
pub use vetorim_core::{
    Affine, Arrow, ClosedPath, Easing, Gradient, GradientAxis, Knot, Lettering, PathPart, Point,
    Shape,
};
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scene_groups: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub radio_groups: Vec<Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub combo_lists: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sliders: Vec<[String; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub text_inputs: Vec<[String; 2]>,
    pub version: u32,
    pub background: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_limit_ms: Option<u32>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_goal"
    )]
    pub collection_goal: Option<u16>,
    pub objects: Vec<Object>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Object {
    /// A video group displays its child groups in paint order, one at a time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_frame_ms: Option<u32>,
    /// Unsigned mono samples at 8000 Hz. Absent on silent objects.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pcm8: Vec<u8>,
    pub id: String,
    #[serde(default = "opaque", skip_serializing_if = "is_opaque")]
    pub opacity: u8,
    #[serde(default, skip_serializing_if = "zero_angle")]
    pub angle: i16,
    #[serde(default = "unit_scale", skip_serializing_if = "is_unit_scale")]
    pub scale_x_percent: i16,
    #[serde(default = "unit_scale", skip_serializing_if = "is_unit_scale")]
    pub scale_y_percent: i16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    pub shape: Shape,
    pub pos: Point,
    pub size: Point,
    pub color: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_gradient"
    )]
    pub gradient: Option<Gradient<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion: Option<Motion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_click: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<Arrow>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<Program>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Motion {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_shape_target"
    )]
    pub shape_target: Option<ClosedPath>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "read_opacity_keys"
    )]
    pub opacity_keys: Vec<[u16; 2]>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "read_rotation_keys"
    )]
    pub rotation_keys: Vec<[i16; 2]>,
    pub delta: Point,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waypoints: Vec<Point>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "read_weights"
    )]
    pub weights: Vec<u8>,
    #[serde(default, skip_serializing_if = "Easing::is_smooth")]
    pub easing: Easing,
    pub period_ms: u32,
    pub playing: bool,
}
fn zero_angle(angle: &i16) -> bool {
    *angle == 0
}
fn unit_scale() -> i16 {
    100
}
fn is_unit_scale(scale: &i16) -> bool {
    *scale == 100
}

impl Object {
    pub fn has_transform(&self) -> bool {
        self.angle != 0 || self.scale_x_percent != 100 || self.scale_y_percent != 100
    }
    fn scale_bounds(&self) -> (f64, f64) {
        let x = f64::from(self.scale_x_percent).abs() / 100.;
        let y = f64::from(self.scale_y_percent).abs() / 100.;
        (x.min(y), x.max(y))
    }
}
fn opaque() -> u8 {
    100
}
fn is_opaque(n: &u8) -> bool {
    *n == 100
}
// Only an omitted field selects the dynamic all-target rule.
fn read_gradient<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Gradient<String>>, D::Error> {
    use serde::de::{Error, MapAccess, Visitor, value::MapAccessDeserializer};
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Stops {
        axis: String,
        end: String,
    }
    struct Paint;
    impl<'de> Visitor<'de> for Paint {
        type Value = Gradient<String>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a gradient object with axis and end")
        }
        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
            let stops = Stops::deserialize(MapAccessDeserializer::new(map))?;
            let axis = match stops.axis.as_str() {
                "horizontal" => GradientAxis::Horizontal,
                "vertical" => GradientAxis::Vertical,
                _ => {
                    return Err(A::Error::custom(
                        "Expected horizontal or vertical gradient axis",
                    ));
                }
            };
            Ok(Gradient {
                axis,
                end: stops.end,
            })
        }
    }
    d.deserialize_map(Paint).map(Some)
}

fn read_goal<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<u16>, D::Error> {
    u16::deserialize(deserializer).map(Some)
}

#[test]
fn omitted_goal_is_distinct_from_null() {
    let absent = br##"{"version":1,"background":"#123456","objects":[]}"##;
    assert_eq!(Scene::parse(absent).unwrap().collection_goal, None);
    let explicit = br##"{"version":1,"background":"#123456","objects":[],"collection_goal":null}"##;
    assert!(Scene::parse(explicit).is_err());
}

fn read_weights<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
    let weights = Vec::<u8>::deserialize(deserializer)?;
    if weights.is_empty() {
        return Err(serde::de::Error::custom("omit weights for equal timing"));
    }
    Ok(weights)
}
fn read_shape_target<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<ClosedPath>, D::Error> {
    ClosedPath::deserialize(d).map(Some)
}
fn read_rotation_keys<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<[i16; 2]>, D::Error> {
    let keys = Vec::<[i16; 2]>::deserialize(d)?;
    if keys.is_empty() {
        return Err(serde::de::Error::custom(
            "Omit rotation_keys for constant rotation",
        ));
    }
    Ok(keys)
}
fn read_opacity_keys<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<[u16; 2]>, D::Error> {
    let keys = Vec::<[u16; 2]>::deserialize(d)?;
    if keys.is_empty() {
        return Err(serde::de::Error::custom(
            "Omit opacity_keys for constant opacity",
        ));
    }
    Ok(keys)
}
impl Motion {
    pub const MAX_ROTATION_KEYS: usize = 32;
    pub fn valid_rotation_keys(&self) -> bool {
        self.rotation_keys.len() <= Self::MAX_ROTATION_KEYS
            && self
                .rotation_keys
                .iter()
                .all(|[time, value]| (1..=999).contains(time) && (-3600..=3600).contains(value))
            && self.rotation_keys.windows(2).all(|p| p[0][0] < p[1][0])
    }
    pub const MAX_OPACITY_KEYS: usize = 32;
    pub fn valid_opacity_keys(&self) -> bool {
        self.opacity_keys.len() <= Self::MAX_OPACITY_KEYS
            && self
                .opacity_keys
                .iter()
                .all(|[time, value]| (1..=999).contains(time) && *value <= 100)
            && self.opacity_keys.windows(2).all(|p| p[0][0] < p[1][0])
    }
    pub fn leg_weight(&self, leg: usize) -> u8 {
        self.weights.get(leg).copied().unwrap_or(1)
    }
    pub fn valid_weights(&self) -> bool {
        self.weights.is_empty()
            || (self.weights.len() == self.waypoints.len() + 2
                && self.weights.iter().all(|v| (1..=100).contains(v)))
    }
    pub const MAX_WAYPOINTS: usize = 15;
}
pub fn rgb(s: &str) -> Result<u32, String> {
    s.strip_prefix('#')
        .filter(|v| v.len() == 6 && v.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|v| u32::from_str_radix(v, 16).ok())
        .ok_or_else(|| format!("invalid color {s}, use #RRGGBB"))
}
pub fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn bounded(p: Point) -> bool {
    [p.x, p.y].iter().all(|n| (-10000..=10000).contains(n))
}
#[derive(Serialize)]
pub struct CollectionControls {
    pub required: usize,
    pub arrows: Vec<Arrow>,
    pub minimum_pointer_collections: usize,
}
impl Scene {
    /// Static coverage of direct keyboard collection in a validated compiled scene.
    pub fn collection_controls(&self) -> Option<CollectionControls> {
        let count = self.collectible_count();
        if count == 0 {
            return None;
        }
        let required = self.collection_goal.map_or(count, usize::from);
        let arrows: Vec<_> = self
            .objects
            .iter()
            .filter(|o| o.code.as_ref().is_some_and(Program::is_collect))
            .filter_map(|o| o.key)
            .collect();
        Some(CollectionControls {
            required,
            minimum_pointer_collections: required.saturating_sub(arrows.len()),
            arrows,
        })
    }

    pub fn read(path: impl AsRef<Path>) -> Result<Self, String> {
        Self::read_from(File::open(path).map_err(|e| e.to_string())?)
    }
    /// Apply the same size and encoding checks to an already opened source.
    pub fn read_from(reader: impl Read) -> Result<Self, String> {
        let mut bytes = Vec::new();
        reader
            .take(2_000_001)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > 2_000_000 {
            return Err("file exceeds the 2 MB limit".into());
        }
        Self::parse(&bytes)
    }
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(bytes))
            .map_err(|e| e.to_string())
    }
    fn encoded(&self) -> Result<Vec<u8>, String> {
        let data = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        if data.len() > 2_000_000 {
            return Err("file exceeds the 2 MB limit".into());
        }
        Ok(data)
    }
    pub fn write_to(&self, out: &mut impl Write) -> Result<(), String> {
        out.write_all(&self.encoded()?).map_err(|e| e.to_string())
    }
    pub fn save_new(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let data = self.encoded()?;
        File::create_new(path)
            .and_then(|mut f| f.write_all(&data))
            .map_err(|e| e.to_string())
    }
    /// Link externally supplied programs without coupling the document to a compiler.
    pub fn link_controller(
        &self,
        compile: impl FnOnce(&[Object]) -> Result<std::collections::HashMap<String, Program>, String>,
    ) -> Result<Self, String> {
        self.link_script(|objects| {
            Ok(vetorim_bytecode::ScriptBindings {
                programs: compile(objects)?,
                ..Default::default()
            })
        })
    }

    pub fn link_script(
        &self,
        compile: impl FnOnce(&[Object]) -> Result<vetorim_bytecode::ScriptBindings, String>,
    ) -> Result<Self, String> {
        if self.objects.len() > 512
            || self
                .objects
                .iter()
                .any(|o| o.code.is_some() || o.on_click.is_some())
        {
            return Err("Expected up to 512 visual objects without code or on_click".into());
        }
        if !self.text_inputs.is_empty() {
            return Err("text_inputs is reserved for compiled scenes".into());
        }
        if !self.sliders.is_empty() {
            return Err("sliders is reserved for compiled scenes".into());
        }
        if !self.combo_lists.is_empty() {
            return Err("combo_lists is reserved for compiled scenes".into());
        }
        if !self.radio_groups.is_empty() {
            return Err("radio_groups is reserved for compiled scenes".into());
        }
        if !self.scene_groups.is_empty() {
            return Err("scene_groups is reserved for compiled scenes".into());
        }
        let mut bindings = compile(&self.objects)?;
        let mut linked = self.clone();
        for id in bindings.labels {
            if !self
                .objects
                .iter()
                .any(|o| o.id == id && matches!(o.shape, Shape::Text(_)))
            {
                return Err(format!("{id}: Label requires vector text"));
            }
        }
        linked.text_inputs = bindings
            .inputs
            .into_iter()
            .map(|(id, label)| [id, label])
            .collect();
        linked.sliders = bindings
            .sliders
            .into_iter()
            .map(|(id, thumb)| [id, thumb])
            .collect();
        linked.radio_groups = bindings.radio_groups;
        linked.scene_groups = bindings.scene_groups;
        for o in &mut linked.objects {
            o.code = bindings.programs.remove(&o.id);
            if let Some(arrow) = bindings.arrows.remove(&o.id) {
                if o.key.is_some() {
                    return Err(format!("{}: key already set in drawing", o.id));
                }
                o.key = Some(arrow.parse()?);
            }
        }
        for id in bindings.videos {
            if !self
                .objects
                .iter()
                .any(|o| o.id == id && o.video_frame_ms.is_some())
            {
                return Err(format!("{id}: Video requires a frame sequence"));
            }
        }
        for id in bindings.sounds {
            if !self
                .objects
                .iter()
                .any(|o| o.id == id && !o.pcm8.is_empty())
            {
                return Err(format!("{id}: Audio requires pcm8 samples"));
            }
        }
        for id in bindings.images {
            let root = linked
                .objects
                .iter()
                .position(|o| o.id == id && o.shape == Shape::Group)
                .ok_or_else(|| format!("{id}: Image requires a group"))?;
            let mut runs = linked
                .objects
                .iter()
                .enumerate()
                .filter(|(_, o)| o.parent.as_ref() == Some(&id))
                .peekable();
            if runs.peek().is_none()
                || runs.any(|(i, o)| {
                    i <= root
                        || o.shape != Shape::Rect
                        || o.motion.is_some()
                        || o.code.is_some()
                        || o.key.is_some()
                        || linked
                            .objects
                            .iter()
                            .any(|child| child.parent.as_ref() == Some(&o.id))
                })
            {
                return Err(format!(
                    "{id}: Image requires passive rectangle leaves painted after the group"
                ));
            }
        }
        for (owner, (list, caption)) in bindings.combo_boxes {
            let header = linked
                .objects
                .iter()
                .position(|o| o.id == owner)
                .ok_or_else(|| format!("Unknown ComboBox {owner}"))?;
            if !linked
                .objects
                .iter()
                .any(|o| o.id == list && o.parent.as_ref() == Some(&owner))
                || !linked.objects[header + 1..].iter().any(|o| {
                    o.id == caption
                        && o.parent.as_ref() == Some(&owner)
                        && matches!(o.shape, Shape::Text(_))
                        && o.code.is_none()
                        && o.key.is_none()
                        && o.motion.is_none()
                })
            {
                return Err(format!(
                    "{owner}: expected a child list and passive caption painted after the header"
                ));
            }
            linked.combo_lists.push(list);
        }
        for (id, mark) in bindings.check_marks {
            let owner = linked
                .objects
                .iter()
                .position(|o| {
                    o.id == id
                        && o.motion.is_none()
                        && o.code.as_ref().is_some_and(|p| !p.is_timed())
                        && o.shape != Shape::Group
                })
                .ok_or_else(|| format!("{id}: expected a static control with a clickable shape"))?;
            if !linked.objects[owner + 1..].iter().any(|o| {
                o.id == mark
                    && o.parent.as_deref() == Some(&id)
                    && o.motion.is_none()
                    && o.key.is_none()
                    && o.code.is_none()
                    && o.shape != Shape::Group
            }) || linked
                .objects
                .iter()
                .any(|o| o.parent.as_deref() == Some(&mark))
            {
                return Err(format!(
                    "{mark}: expected a passive leaf above control {id}"
                ));
            }
        }
        if !bindings.programs.is_empty() || !bindings.arrows.is_empty() {
            return Err("Unresolved controller binding".into());
        }
        linked.validate()?;
        Ok(linked)
    }

    pub fn compile(
        &self,
        compiler: impl Fn(&str) -> Result<Program, String>,
    ) -> Result<Self, String> {
        if !self.text_inputs.is_empty() {
            return Err("text_inputs is reserved for compiled scenes".into());
        }
        if !self.sliders.is_empty() {
            return Err("sliders is reserved for compiled scenes".into());
        }
        if !self.combo_lists.is_empty() {
            return Err("combo_lists is reserved for compiled scenes".into());
        }
        if !self.radio_groups.is_empty() {
            return Err("radio_groups is reserved for compiled scenes".into());
        }
        if !self.scene_groups.is_empty() {
            return Err("scene_groups is reserved for compiled scenes".into());
        }
        let mut result = self.clone();
        for o in &mut result.objects {
            if o.code.is_some() {
                return Err(format!("{}: code is reserved for compiled scenes", o.id));
            }
            if let Some(script) = o.on_click.take() {
                o.code = Some(compiler(&script).map_err(|e| format!("{}: {e}", o.id))?)
            }
        }
        result.validate()?;
        Ok(result)
    }
    /// Resolve IDs once, preserving the source array as the paint order.
    pub fn parent_indices(&self) -> Result<Vec<Option<usize>>, String> {
        let indices: std::collections::HashMap<_, _> = self
            .objects
            .iter()
            .enumerate()
            .map(|(i, o)| (o.id.as_str(), i))
            .collect();
        self.objects
            .iter()
            .map(|o| {
                let Some(id) = o.parent.as_deref() else {
                    return Ok(None);
                };
                let &i = indices
                    .get(id)
                    .ok_or_else(|| format!("{}: missing parent {id}", o.id))?;
                if self.objects[i]
                    .code
                    .as_ref()
                    .is_some_and(Program::is_collect)
                {
                    return Err(format!("{}: a collectible cannot be a parent", o.id));
                }
                Ok(Some(i))
            })
            .collect()
    }
    /// Count collectible objects in a compiled scene.
    pub fn collectible_count(&self) -> usize {
        self.objects
            .iter()
            .filter(|o| o.code.as_ref().is_some_and(Program::is_collect))
            .count()
    }
    /// Merge declarations from all linked listeners without exposing runtime state.
    pub fn controller_flags(&self) -> Result<std::collections::BTreeMap<String, bool>, String> {
        let mut result = std::collections::BTreeMap::new();
        for flag in self
            .objects
            .iter()
            .filter_map(|o| o.code.as_ref())
            .flat_map(|p| p.flags())
        {
            if result
                .insert(flag.name.clone(), flag.initial)
                .is_some_and(|old| old != flag.initial)
            {
                return Err(format!("Conflicting initializer for {}", flag.name));
            }
            if result.len() > Program::FLAG_LIMIT {
                return Err("Too many Boolean fields".into());
            }
        }
        Ok(result)
    }
    pub fn controller_texts(&self) -> Result<std::collections::BTreeMap<String, String>, String> {
        let mut values = std::collections::BTreeMap::new();
        for field in self
            .objects
            .iter()
            .filter_map(|o| o.code.as_ref())
            .flat_map(|p| p.texts())
        {
            if values
                .insert(field.name.clone(), field.initial.clone())
                .is_some_and(|prev| prev != field.initial)
                || values.len() > vetorim_bytecode::TEXT_FIELDS
            {
                return Err("Conflicting or excessive String fields".into());
            }
        }
        Ok(values)
    }
    pub fn controller_numbers(&self) -> Result<std::collections::BTreeMap<String, f64>, String> {
        let mut result = std::collections::BTreeMap::<String, f64>::new();
        for field in self
            .objects
            .iter()
            .filter_map(|o| o.code.as_ref())
            .flat_map(|p| p.numbers())
        {
            let value = field.initial.value();
            if result
                .insert(field.name.clone(), value)
                .is_some_and(|old| old.to_bits() != value.to_bits())
            {
                return Err(format!("Conflicting Number initializer for {}", field.name));
            }
            if result.len() > Program::NUMBER_LIMIT {
                return Err("Too many Number fields".into());
            }
        }
        Ok(result)
    }
    pub fn controller_counters(&self) -> Result<std::collections::BTreeMap<String, i32>, String> {
        let mut result = std::collections::BTreeMap::new();
        let mut visibility = std::collections::BTreeMap::new();
        for counter in self
            .objects
            .iter()
            .filter_map(|o| o.code.as_ref())
            .flat_map(|p| p.counters())
        {
            if visibility
                .insert(&counter.name, counter.public)
                .is_some_and(|old| old != counter.public)
            {
                return Err(format!("Conflicting visibility for {}", counter.name));
            }
            if result
                .insert(counter.name.clone(), counter.initial)
                .is_some_and(|old| old != counter.initial)
            {
                return Err(format!("Conflicting initializer for {}", counter.name));
            }
            if result.len() > Program::COUNTER_LIMIT {
                return Err("Too many int fields".into());
            }
        }
        Ok(result)
    }
    pub fn validate(&self) -> Result<(), String> {
        self.validated_poses().map(drop)
    }
    /// A pose bank per layer, empty for static geometry. Only source and target are serialized.
    pub fn validated_poses(&self) -> Result<Vec<Vec<ClosedPath>>, String> {
        if self.version != 1 || self.objects.len() > 512 {
            return Err("expected version 1 and at most 512 objects".into());
        }
        for (root, video) in self.objects.iter().enumerate() {
            let Some(ms) = video.video_frame_ms else {
                continue;
            };
            let frames: Vec<_> = self
                .objects
                .iter()
                .enumerate()
                .filter(|(_, o)| o.parent.as_ref() == Some(&video.id))
                .collect();
            if !(20..=60000).contains(&ms)
                || video.shape != Shape::Group
                || !(2..=64).contains(&frames.len())
            {
                return Err(format!(
                    "{}: expected 2 to 64 Video frames at 20 to 60000 ms each",
                    video.id
                ));
            }
            for (i, frame) in frames {
                if i <= root
                    || frame.shape != Shape::Group
                    || frame.video_frame_ms.is_some()
                    || frame.code.is_some()
                    || frame.key.is_some()
                    || frame.motion.is_some()
                {
                    return Err(format!(
                        "{}: expected passive Video frame groups after parent",
                        frame.id
                    ));
                }
                let mut runs = self
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| o.parent.as_ref() == Some(&frame.id))
                    .peekable();
                if runs.peek().is_none()
                    || runs.any(|(k, run)| {
                        k <= i
                            || run.shape != Shape::Rect
                            || run.code.is_some()
                            || run.key.is_some()
                            || run.motion.is_some()
                            || self
                                .objects
                                .iter()
                                .any(|child| child.parent.as_ref() == Some(&run.id))
                    })
                {
                    return Err(format!(
                        "{}: expected passive Video rectangle leaves",
                        frame.id
                    ));
                }
            }
        }
        if self.objects.iter().any(|o| o.pcm8.len() > 8000)
            || self.objects.iter().map(|o| o.pcm8.len()).sum::<usize>() > 32000
        {
            return Err("Audio exceeds 8000 samples per object or 32000 per scene".into());
        }
        let mut samples: usize = self
            .objects
            .iter()
            .map(|o| match &o.shape {
                Shape::Path(path) => path.contour().len(),
                Shape::Text(label) => label.spans().count() * 4,
                _ => 0,
            })
            .sum();
        if samples > 32768 {
            return Err("Scene exceeds 32768 path and lettering samples".into());
        }
        let mut replacements = HashSet::new();
        let mut groups = HashSet::new();
        for id in &self.scene_groups {
            if !groups.insert(id)
                || !self
                    .objects
                    .iter()
                    .any(|o| &o.id == id && o.shape == Shape::Group && o.parent.is_none())
            {
                return Err(format!("Expected a distinct top-level scene group: {id}"));
            }
        }
        let mut labels = HashSet::new();
        for label in self
            .objects
            .iter()
            .filter_map(|o| o.code.as_ref()?.frame_label())
        {
            if !labels.insert(label) {
                return Err(format!("Duplicate frame label {label}"));
            }
        }
        let mut programs = self.objects.iter().filter_map(|o| o.code.as_ref());
        if let Some(first) = programs.next() {
            for p in programs {
                if (!first.bounds().is_empty() || !p.bounds().is_empty())
                    && (p.bounds() != first.bounds()
                        || p.counters() != first.counters()
                        || p.numbers() != first.numbers())
                {
                    return Err("Conflicting bounded array storage".into());
                }
            }
        }
        let flags = self.controller_flags()?;
        let numbers = self.controller_numbers()?;
        let texts = self.controller_texts()?;
        if texts
            .keys()
            .any(|id| flags.contains_key(id) || numbers.contains_key(id))
            || numbers.keys().any(|id| flags.contains_key(id))
            || self.controller_counters()?.keys().any(|id| {
                flags.contains_key(id) || numbers.contains_key(id) || texts.contains_key(id)
            })
        {
            return Err("Conflicting controller field types".into());
        }
        rgb(&self.background)?;
        if let Some(goal) = self.collection_goal
            && !(1..=self.collectible_count()).contains(&usize::from(goal))
        {
            return Err("Collection goal must be positive and no greater than the number of targets. Lower the goal or select all targets first.".into());
        }
        if let Some(limit) = self.time_limit_ms {
            if !(100..=3_600_000).contains(&limit) {
                return Err("Time limit must be 100 through 3600000 milliseconds".into());
            }
            if !self
                .objects
                .iter()
                .any(|o| o.code.as_ref().is_some_and(Program::is_collect))
            {
                return Err("A time limit needs a collectible. Remove the limit before deleting the last target.".into());
            }
        }
        if self
            .objects
            .iter()
            .filter(|o| o.code.as_ref().is_some_and(Program::is_timed))
            .count()
            > Program::TIMED_LIMIT
        {
            return Err("Maximum eight timed listeners".into());
        }
        // Button input state applies only to static layers with their own listener.
        let button_target = |id: &str| {
            self.objects.iter().any(|o| {
                o.id == id && o.motion.is_none() && o.code.as_ref().is_some_and(|p| !p.is_timed())
            })
        };
        let mut inputs = HashSet::new();
        let mut input_labels = HashSet::new();
        for [id, label] in &self.text_inputs {
            let Some((idx, field)) = self.objects.iter().enumerate().find(|(_, o)| o.id == *id)
            else {
                return Err(format!("Unknown TextInput {id}"));
            };
            if !inputs.insert(id.as_str())
                || !input_labels.insert(label.as_str())
                || !button_target(id)
                || field.shape != Shape::Rect
                || field.key.is_some()
                || !self.objects[idx + 1..].iter().any(|o| {
                    o.id == *label
                        && o.parent.as_ref() == Some(id)
                        && o.motion.is_none()
                        && o.code.is_none()
                        && o.key.is_none()
                        && matches!(&o.shape,Shape::Text(text) if text.as_str()=="-")
                })
                || self
                    .objects
                    .iter()
                    .any(|o| o.parent.as_ref() == Some(label))
            {
                return Err(format!("Invalid TextInput or placeholder for {id}"));
            }
            // 12 characters and one focus marker, at most three spans per row.
            samples += 13 * 7 * 3 * 4;
            if samples > 32768 {
                return Err("Scene exceeds 32768 samples including text input".into());
            }
        }
        let mut sliders = HashSet::new();
        let mut thumbs = HashSet::new();
        for [id, thumb] in &self.sliders {
            let Some((idx, track)) = self.objects.iter().enumerate().find(|(_, o)| o.id == *id)
            else {
                return Err(format!("Unknown Slider {id}"));
            };
            if inputs.contains(id.as_str())
                || input_labels.contains(thumb.as_str())
                || !sliders.insert(id.as_str())
                || !thumbs.insert(thumb.as_str())
                || !button_target(id)
                || track.shape != Shape::Rect
                || !self.objects[idx + 1..].iter().any(|o| {
                    o.id == *thumb
                        && o.parent.as_ref() == Some(id)
                        && o.motion.is_none()
                        && o.code.is_none()
                        && o.key.is_none()
                        && o.shape != Shape::Group
                        && o.pos.x == 0
                        && o.angle == 0
                        && o.scale_x_percent == 100
                        && o.scale_y_percent == 100
                        && o.pos.y >= 0
                        && i64::from(o.pos.y) + i64::from(o.size.y) <= i64::from(track.size.y)
                        && i64::from(track.size.x) - i64::from(o.size.x) >= 100
                })
                || self
                    .objects
                    .iter()
                    .any(|o| o.parent.as_ref() == Some(thumb))
            {
                return Err(format!("Invalid Slider track or thumb for {id}"));
            }
        }
        let mut combos = HashSet::new();
        for list in &self.combo_lists {
            let Some((idx, layer)) = self.objects.iter().enumerate().find(|(_, o)| o.id == *list)
            else {
                return Err(format!("Unknown combo list {list}"));
            };
            let Some(parent) = layer.parent.as_deref() else {
                return Err(format!("Missing ComboBox for {list}"));
            };
            if inputs.contains(parent)
                || !combos.insert(parent)
                || !button_target(parent)
                || layer.shape != Shape::Group
                || layer.motion.is_some()
                || layer.code.is_some()
                || layer.key.is_some()
                || !self.objects[..idx]
                    .iter()
                    .any(|o| o.id == parent && o.shape != Shape::Group)
                || self.objects[idx + 1..]
                    .iter()
                    .filter(|o| {
                        o.parent.as_ref() == Some(list)
                            && o.shape != Shape::Group
                            && o.motion.is_none()
                            && o.code.as_ref().is_some_and(|p| !p.is_timed())
                    })
                    .count()
                    < 2
            {
                return Err(format!(
                    "Expected a passive group with at least two static options for {parent}"
                ));
            }
        }
        let mut radio_marks = HashSet::new();
        let mut owners = HashSet::new();
        for group in &self.radio_groups {
            if group.len() < 2 {
                return Err("A radio group needs at least two choices".into());
            }
            for mark in group {
                let Some((idx, layer)) =
                    self.objects.iter().enumerate().find(|(_, o)| o.id == *mark)
                else {
                    return Err(format!("Unknown radio mark {mark}"));
                };
                let Some(parent) = layer.parent.as_deref() else {
                    return Err(format!("Missing owner for {mark}"));
                };
                if inputs.contains(parent)
                    || input_labels.contains(mark.as_str())
                    || !radio_marks.insert(mark.as_str())
                    || !owners.insert(parent)
                    || !button_target(parent)
                    || !self.objects[..idx]
                        .iter()
                        .any(|o| o.id == parent && o.shape != Shape::Group)
                    || layer.shape == Shape::Group
                    || layer.motion.is_some()
                    || layer.key.is_some()
                    || layer.code.is_some()
                    || self.objects.iter().any(|o| o.parent.as_ref() == Some(mark))
                {
                    return Err(format!("Invalid radio mark {mark}"));
                }
            }
        }
        let mut keys = HashSet::new();
        let mut ids = HashSet::new();
        for o in &self.objects {
            if !valid_id(&o.id) || !ids.insert(&o.id) {
                return Err(format!("invalid or duplicate ID: {}", o.id));
            }
            rgb(&o.color)?;
            if let Some(fill) = &o.gradient {
                rgb(&fill.end)?;
            }
            if !(-3600..=3600).contains(&o.angle)
                || [o.scale_x_percent, o.scale_y_percent]
                    .iter()
                    .any(|s| !(10..=1000).contains(&s.unsigned_abs()))
            {
                return Err(format!(
                    "{}: expected degrees within +/-3600 and signed scale magnitudes from 10 to 1000 percent",
                    o.id
                ));
            }
            if o.opacity > 100 {
                return Err(format!("{}: opacity must be 0 through 100", o.id));
            }
            if !bounded(o.pos) || !bounded(o.size) || o.size.x <= 0 || o.size.y <= 0 {
                return Err(format!("{}: invalid geometry", o.id));
            }
            if let Some(m) = &o.motion
                && !m.valid_rotation_keys()
            {
                return Err(format!(
                    "{}: expected at most 32 increasing rotation keys [time 1-999, degrees -3600 to 3600]",
                    o.id
                ));
            }
            if let Some(m) = &o.motion
                && !m.valid_opacity_keys()
            {
                return Err(format!(
                    "{}: expected at most 32 increasing opacity keys [time 1-999, percent 0-100]",
                    o.id
                ));
            }
            if let Some(m) = &o.motion
                && (!m.valid_weights()
                    || !bounded(m.delta)
                    || m.waypoints.len() > Motion::MAX_WAYPOINTS
                    || m.waypoints.iter().any(|p| !bounded(*p))
                    || !(100..=3600000).contains(&m.period_ms))
            {
                return Err(format!("{}: invalid motion", o.id));
            }
            if let Some(key) = o.key {
                if !keys.insert(key) {
                    return Err(format!("{}: {key:?} is already assigned", o.id));
                }
                if o.code.as_ref().is_none_or(|p| p.is_timed()) {
                    return Err(format!("{}: key requires an action", o.id));
                }
            }
            if o.on_click.is_some() {
                return Err("compile the project before playback".into());
            }
            if let Some(program) = &o.code {
                if let Some(id) = program.enabled_conditions().find(|id| !button_target(id)) {
                    return Err(format!("{}: invalid button condition {id}", o.id));
                }
                if let Some(id) = program
                    .visibility_conditions()
                    .find(|&id| !self.objects.iter().any(|t| t.id == id))
                {
                    return Err(format!("{}: unknown visibility condition {id}", o.id));
                }
                if let Some(id) = program
                    .overlap_targets()
                    .find(|&id| !self.objects.iter().any(|o| o.id == id))
                {
                    return Err(format!("{}: unknown overlap target {id}", o.id));
                }
                if let Some(id) = program.motion_conditions().find(|&id| {
                    !self
                        .objects
                        .iter()
                        .any(|t| t.id == id && t.motion.is_some())
                }) {
                    return Err(format!(
                        "{}: condition {id} is missing or has no motion",
                        o.id
                    ));
                }
                let alternate = program
                    .otherwise()
                    .iter()
                    .map(|i| (i.op, i.target.as_str()));
                for (index, (op, target)) in program.instructions().chain(alternate).enumerate() {
                    if op.writes_flag()
                        || op.writes_counter()
                        || matches!(op, Op::Numeric(_) | Op::Array(_) | Op::Text(_))
                    {
                        continue;
                    }
                    if let Op::ReadInput(_) = op {
                        if !inputs.contains(target) {
                            return Err(format!("Unknown TextInput {target}"));
                        }
                        continue;
                    }
                    if input_labels.contains(target)
                        && matches!(
                            op,
                            Op::Label(_)
                                | Op::Show
                                | Op::Hide
                                | Op::ToggleVisible
                                | Op::VisibleIf { .. }
                        )
                    {
                        return Err(format!("TextInput owns caption {target}"));
                    }
                    if let Op::Label(slot) = op {
                        if !self
                            .objects
                            .iter()
                            .any(|t| t.id == target && matches!(t.shape, Shape::Text(_)))
                        {
                            return Err(format!("{target}: Label requires vector text"));
                        }
                        let value = &program.literals()[usize::from(slot)];
                        if replacements.insert((target, value)) {
                            let text = Lettering::try_from(value.clone())?;
                            samples += text.spans().count() * 4;
                            if samples > 32768 {
                                return Err(
                                    "Scene exceeds 32768 samples including label variants".into()
                                );
                            }
                        }
                        continue;
                    }
                    if matches!(op, Op::SetSlider(_) | Op::ReadSlider(_)) {
                        if !sliders.contains(target) {
                            return Err(format!("Unknown Slider {target}"));
                        }
                        continue;
                    }
                    if thumbs.contains(target)
                        && matches!(
                            op,
                            Op::MoveBy { .. }
                                | Op::Shift { .. }
                                | Op::Position { .. }
                                | Op::Transform { .. }
                        )
                    {
                        return Err(format!("Use Slider.value to position {target}"));
                    }
                    if op == Op::SelectChoice {
                        if !radio_marks.contains(target) {
                            return Err(format!("Unknown radio choice {target}"));
                        }
                        continue;
                    }
                    if op == Op::ActivateScene {
                        if !self.scene_groups.iter().any(|id| id == target) {
                            return Err(format!("Unknown scene group {target}"));
                        }
                        continue;
                    }
                    if matches!(op, Op::PlayVideo | Op::PauseVideo | Op::ResetVideo) {
                        if !self
                            .objects
                            .iter()
                            .any(|o| o.id == target && o.video_frame_ms.is_some())
                        {
                            return Err(format!("{target}: missing Video sequence"));
                        }
                        continue;
                    }
                    if matches!(op, Op::StartSound | Op::StopSound) {
                        if !self
                            .objects
                            .iter()
                            .any(|o| o.id == target && !o.pcm8.is_empty())
                        {
                            return Err(format!("{target}: missing Audio samples"));
                        }
                        continue;
                    }
                    if matches!(op, Op::PlayTree | Op::PauseTree | Op::ResetTree) {
                        if !self
                            .objects
                            .iter()
                            .any(|t| t.id == target && t.shape == Shape::Group)
                        {
                            return Err(format!("{}: expected group target {target}", o.id));
                        }
                        continue;
                    }
                    if matches!(op, Op::Enable | Op::Disable | Op::ToggleEnabled) {
                        if !button_target(target) {
                            return Err(format!("{}: invalid button target {target}", o.id));
                        }
                        continue;
                    }
                    if matches!(
                        op,
                        Op::MoveBy { .. }
                            | Op::Shift { .. }
                            | Op::Alpha(_)
                            | Op::ReadAlpha(_)
                            | Op::Transform { .. }
                            | Op::ReadTransform { .. }
                            | Op::ReadPosition { .. }
                            | Op::Position { .. }
                    ) {
                        if !self.objects.iter().any(|t| t.id == target) {
                            return Err(format!("{}: unknown movement target {target}", o.id));
                        }
                        continue;
                    }
                    if matches!(
                        op,
                        Op::Show | Op::Hide | Op::ToggleVisible | Op::VisibleIf { .. }
                    ) {
                        if radio_marks.contains(target) {
                            return Err(format!("Use select() to change radio mark {target}"));
                        }
                        if !self.objects.iter().any(|t| t.id == target) {
                            return Err(format!("{}: unknown visibility target {target}", o.id));
                        }
                        continue;
                    }
                    if op == Op::Collect {
                        if target != o.id {
                            return Err(format!("{}: collect must target the object itself", o.id));
                        }
                    } else if !self
                        .objects
                        .iter()
                        .any(|t| t.id == target && t.motion.is_some())
                    {
                        return Err(format!(
                            "{}: instruction {}: target {target} is missing or has no motion",
                            o.id,
                            index + 1
                        ));
                    }
                }
            }
        }
        let parents = self.parent_indices()?;
        for mut node in 0..parents.len() {
            let mut remaining = parents.len();
            // Conservative bounds on singular values and the sum of translated
            // local offsets. Include all motion endpoints, independent of angle.
            let (mut small, mut large) = self.objects[node].scale_bounds();
            let mut offsets = 1.;
            while let Some(p) = parents[node] {
                if remaining == 0 {
                    return Err(format!("{}: parent cycle", self.objects[node].id));
                }
                remaining -= 1;
                let (lo, hi) = self.objects[p].scale_bounds();
                small *= lo;
                large *= hi;
                offsets = 1. + offsets * hi;
                node = p;
            }
            if small < 0.001 || large > 1000. || offsets > 575. {
                return Err("Transform hierarchy exceeds stable scale or position bounds".into());
            }
        }
        let mut banks = Vec::with_capacity(self.objects.len());
        for o in &self.objects {
            let mut bank = Vec::new();
            if let Some(target) = o.motion.as_ref().and_then(|m| m.shape_target.as_ref()) {
                let Shape::Path(source) = &o.shape else {
                    return Err(format!("{}: shape_target requires a path layer", o.id));
                };
                bank.push(source.clone());
                for step in 1..=64 {
                    let pose = source
                        .tween_pose(target, step)
                        .map_err(|e| format!("{}: shape step {step}: {e}", o.id))?;
                    samples += pose.contour().len();
                    if samples > 32768 {
                        return Err(format!(
                            "{}: scene exceeds 32768 samples including shape tweens",
                            o.id
                        ));
                    }
                    bank.push(pose);
                }
            }
            banks.push(bank);
        }
        Ok(banks)
    }
}

#[test]
fn validate_compiled_programs() {
    let original = include_bytes!("../../../examples/balloon.vplay");
    let scene = Scene::parse(original).unwrap();
    scene.validate().unwrap();
    let mut value = serde_json::to_value(&scene).unwrap();
    let i = scene
        .objects
        .iter()
        .position(|o| o.id == "envelope")
        .unwrap();
    assert_eq!(
        value["objects"][i]["code"],
        serde_json::json!({"op":"toggle","target":"envelope"})
    );
    for bad in [
        serde_json::json!([["pause", "basket"]]),
        serde_json::json!([{"op":"collect","target":"envelope"}]),
        serde_json::json!([{"op":"pause","target":"missing"}]),
        serde_json::json!([{"op":"toggle","target":"panel"}]),
        serde_json::json!([{"op":"reset","target":"envelope","then":[]}]),
        serde_json::json!(vec![
            serde_json::json!({"op":"reset","target":"envelope"});
            16
        ]),
    ] {
        value["objects"][i]["code"]["then"] = bad;
        assert!(
            Scene::parse(&serde_json::to_vec(&value).unwrap())
                .and_then(|s| s.validate())
                .is_err()
        );
    }
}

#[test]
fn validate_controller_branches() {
    use serde_json::json;
    let mut doc: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../../examples/balloon.vplay")).unwrap();
    let code = doc["objects"]
        .as_array()
        .unwrap()
        .iter()
        .position(|o| o["id"] == "envelope")
        .unwrap();
    let call = json!({"op":"pause","target":"basket"});
    let mut positional = doc.clone();
    positional["objects"][code]["code"] =
        json!(["play","envelope",[],{"playing":"envelope","otherwise":[call]}]);
    assert!(Scene::parse(&serde_json::to_vec(&positional).unwrap()).is_err());
    for bad in [
        json!(null),
        json!({}),
        json!({"playing":"envelope","otherwise":[]}),
        json!({"playing":"envelope","guard":false,"otherwise":[]}),
        json!({"playing":"envelope","guard":true,"otherwise":[call]}),
        json!({"playing":"envelope","guard":true}),
        json!({"playing":"missing","guard":true,"otherwise":[]}),
        json!({"guard":true,"otherwise":[]}),
        json!({"playing":"envelope","otherwise":[{"op":{"moveby":{"dx":1,"dy":0}},"target":"missing"}]}),
        json!({"playing":"envelope","otherwise":[{"op":{"moveby":{"dx":-10001,"dy":0}},"target":"sun"}]}),
        json!({"playing":"envelope","otherwise":[{"op":{"moveby":[1,0]},"target":"sun"}]}),
        json!({"playing":"envelope","otherwise":[{"op":{"moveby":{"dx":1,"dy":0,"z":0}},"target":"sun"}]}),
        json!({"playing":"envelope","otherwise":[{"op":{"moveby":{"dx":1}},"target":"sun"}]}),
        json!({"expression":null,"otherwise":[call]}),
        json!({"expression":[],"otherwise":[call]}),
        json!({"expression":["not"],"otherwise":[call]}),
        json!({"expression":["and","playing:basket"],"otherwise":[call]}),
        json!({"expression":["playing:basket","not"],"otherwise":[call]}),
        json!({"expression":["or","playing:basket","playing:sun"],"otherwise":[call]}),
        json!({"expression":["or","playing:basket","visible:missing"],"otherwise":[call]}),
        json!({"expression":["visible:badge:invalid"],"otherwise":[call]}),
        json!({"expression":["visible:"],"otherwise":[call]}),
        json!({"expression":["or","playing:basket","overlap:sun:missing"],"otherwise":[call]}),
        json!({"expression":["overlap:missing:sun"],"otherwise":[call]}),
        json!({"expression":["overlap:sun"],"otherwise":[call]}),
        json!({"expression":["overlap:sun:badge:extra"],"otherwise":[call]}),
        json!({"expression":["overlap::badge"],"otherwise":[call]}),
        json!({"expression":["or","playing:basket","flag:missing"],"otherwise":[call]}),
        json!({"expression":["not","playing:basket"],"playing":"basket","otherwise":[call]}),
        json!({"expression":["xor","playing:basket","playing:basket"],"otherwise":[call]}),
        json!({"expression":vec!["not";32].into_iter().chain(["playing:basket"]).collect::<Vec<_>>(),"otherwise":[call]}),
        json!(["envelope", [call]]),
        json!(["envelope", [["pause", "basket"]]]),
        json!({"playing":"envelope","otherwise":[["pause","basket"]]}),
        json!({"playing":"missing","otherwise":[call]}),
        json!({"playing":"sun","otherwise":[call]}),
        json!({"playing":"envelope","otherwise":[{"op":"pause","target":"sun"}]}),
        json!({"playing":"envelope","otherwise":[{"op":"collect","target":"envelope"}]}),
        json!({"playing":"envelope","otherwise":[call],"unknown":true}),
        json!({"playing":"envelope","otherwise":vec![call.clone();16]}),
    ] {
        doc["objects"][code]["code"]["branch"] = bad;
        assert!(
            Scene::parse(&serde_json::to_vec(&doc).unwrap())
                .and_then(|s| s.validate())
                .is_err()
        );
    }
}

#[test]
fn boolean_bytecode_contract() {
    use serde_json::json;
    let base: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../../examples/flight.json")).unwrap();
    let valid = |first: serde_json::Value, second: Option<serde_json::Value>| {
        let mut doc = base.clone();
        doc["objects"][0]["code"] = first;
        if let Some(code) = second {
            doc["objects"][1]["code"] = code;
        }
        Scene::parse(&serde_json::to_vec(&doc).unwrap())
            .and_then(|s| s.validate())
            .is_ok()
    };
    let flag = json!({"name":"ok","initial":true});
    let good = json!({"op":"flip","target":"ok","flags":[flag]});
    let counter = json!({"name":"ok","initial":0});
    let inc = json!({"op":"increment","target":"ok","counters":[counter]});
    assert!(valid(inc.clone(), Some(inc.clone())));
    let loop_op = json!({"repeat":{"span":1,"limit":32,"field":false}});
    for alternate in [false, true] {
        let check_loop = |op: serde_json::Value, body: serde_json::Value| {
            let mut code = inc.clone();
            code["counters"]
                .as_array_mut()
                .unwrap()
                .push(json!({"name":"index","initial":0}));
            if alternate {
                code["branch"] =
                    json!({"expression":["eq:ok:0"],"otherwise":[{"op":op,"target":"index"},body]});
            } else {
                code["op"] = op;
                code["target"] = json!("index");
                code["then"] = json!([body]);
            }
            if body["op"].get("readslider").is_some() {
                return serde_json::from_value::<Program>(code).is_ok();
            }
            valid(code, None)
        };
        assert!(check_loop(
            loop_op.clone(),
            json!({"op":{"readslider":0},"target":"speed"})
        ));
        assert!(!check_loop(
            loop_op.clone(),
            json!({"op":{"readslider":1},"target":"speed"})
        ));
        let step = json!({"op":"increment","target":"ok"});
        assert!(check_loop(loop_op.clone(), step.clone()));
        for (name, value) in [("span", 0), ("span", 2), ("limit", 33)] {
            let mut bad = loop_op.clone();
            bad["repeat"][name] = json!(value);
            assert!(!check_loop(bad, step.clone()));
        }
        assert!(!check_loop(
            loop_op.clone(),
            json!({"op":"increment","target":"index"})
        ));
        assert!(!check_loop(
            loop_op.clone(),
            json!({"op":loop_op,"target":"index"})
        ));
        assert!(!check_loop(
            json!({"repeat":{"span":1,"field":true,"limit":255}}),
            step
        ));
    }
    let mut text = json!({"texts":[{"name":"label","initial":""}],"literals":["Hello"],
        "op":{"text":{"literal":true,"append":false,"slot":0}},"target":"label"});
    assert!(valid(text.clone(), None));
    for (path, value) in [
        ("/texts/0/name", json!("bad name")),
        ("/texts/0/initial", json!("x".repeat(1025))),
        ("/literals/0", json!("a".repeat(1025))),
        ("/op/text/slot", json!(1)),
        ("/target", json!("ok")),
    ] {
        let mut code = text.clone();
        *code.pointer_mut(path).unwrap() = value;
        assert!(!valid(code, None));
    }
    let mut other = text.clone();
    other["texts"][0]["initial"] = json!("different");
    assert!(!valid(text.clone(), Some(other)));
    text["branch"] = json!({"expression":["texteq:label:label"],"otherwise":[{"op":{"text":{"literal":false,"append":true,"slot":1}},"target":"label"}]});
    assert!(!valid(text.clone(), None));
    text["branch"]["otherwise"][0]["op"]["text"]["slot"] = json!(0);
    assert!(valid(text.clone(), None));
    text["branch"]["expression"][0] = json!("texteq:label:missing");
    assert!(!valid(text, None));
    let bounded = json!({"counters":[{"name":"len","initial":0},{"name":"cell","initial":0},counter],
        "bounds":[{"mask":2,"number":false,"length":0}],
        "op":{"array":{"kind":"fillint","push":true,"mask":2,"field":false,"operand":9,"read":0}},"target":"cell"});
    assert!(valid(bounded.clone(), Some(bounded.clone())));
    assert!(!valid(bounded.clone(), Some(inc.clone())));
    for (path, value) in [
        ("/bounds/0/mask", json!(0)),
        ("/bounds/0/mask", json!(3)),
        ("/bounds/0/length", json!(255)),
        ("/counters/0/initial", json!(1)),
        ("/bounds", json!([])),
        (
            "/bounds",
            json!([{"mask":2,"number":false,"length":0},{"mask":2,"number":false,"length":2}]),
        ),
    ] {
        let mut bad = bounded.clone();
        *bad.pointer_mut(path).unwrap() = value;
        assert!(!valid(bad, None), "{path}");
    }
    for (op, target) in [
        (json!("increment"), "len"),
        (json!("zero"), "cell"),
        (json!({"copyfield":1}), "ok"),
        (json!({"copyfield":255}), "ok"),
        (
            json!({"array":{"kind":"fillint","push":true,"mask":4,"field":false,"operand":9,"read":0}}),
            "ok",
        ),
    ] {
        let mut bad = bounded.clone();
        bad["branch"] = json!({"expression":["eq:len:0"],"otherwise":[{"op":op,"target":target}]});
        assert!(!valid(bad, None));
    }
    for alternate in [false, true] {
        for (mask, number, target, expected) in [
            (2, false, "ok", true),
            (2, false, "len", false),
            (2, false, "cell", false),
            (2, true, "ok", false),
            (4, false, "ok", false),
            (2, false, "missing", false),
        ] {
            let mut code = bounded.clone();
            let op = json!({"array":{"kind":"take","mask":mask,"number":number}});
            if alternate {
                code["branch"] =
                    json!({"expression":["eq:len:0"],"otherwise":[{"op":op,"target":target}]});
            } else {
                code["op"] = op;
                code["target"] = json!(target);
            }
            assert_eq!(valid(code, None), expected);
        }
    }
    let mut invalid_condition = bounded.clone();
    invalid_condition["branch"] =
        json!({"expression":["eq:cell:0"],"otherwise":[{"op":"increment","target":"ok"}]});
    assert!(!valid(invalid_condition, None));
    for ms in [
        json!(0),
        json!(null),
        json!(-20),
        json!(20.5),
        json!(21),
        json!(60020),
    ] {
        let mut timed = inc.clone();
        timed["every_ms"] = ms;
        assert!(!valid(timed, None));
    }
    let mut timed = inc.clone();
    let mut once = inc.clone();
    for n in [json!(1), json!(180000)] {
        once["at_frame"] = n;
        assert!(valid(once.clone(), None));
    }
    for n in [json!(null), json!(0), json!(-1), json!(1.2), json!(180001)] {
        once["at_frame"] = n;
        assert!(!valid(once.clone(), None));
    }
    once["at_frame"] = json!(10);
    for invalid in [json!(""), json!(null), json!("a b"), json!(false)] {
        once["frame_label"] = invalid;
        assert!(!valid(once.clone(), None));
    }
    once["frame_label"] = json!("Dawn");
    assert!(valid(once.clone(), None));
    let mut missing = inc.clone();
    missing["frame_label"] = json!("Dawn");
    assert!(!valid(missing, None));
    once["every_ms"] = json!(20);
    assert!(!valid(once, None));
    timed["every_ms"] = json!(20);
    assert!(valid(timed.clone(), None));
    assert!(!valid(
        json!({"op":"collect","target":"sun","every_ms":20}),
        None
    ));
    let mut too_many = base.clone();
    for i in 0..9 {
        too_many["objects"][i]["code"] = timed.clone();
    }
    assert!(
        Scene::parse(&serde_json::to_vec(&too_many).unwrap())
            .and_then(|s| s.validate())
            .is_err()
    );
    too_many["objects"][8]
        .as_object_mut()
        .unwrap()
        .remove("code");
    assert!(
        Scene::parse(&serde_json::to_vec(&too_many).unwrap())
            .and_then(|s| s.validate())
            .is_ok()
    );
    too_many["objects"][0]["key"] = json!("left");
    assert!(
        Scene::parse(&serde_json::to_vec(&too_many).unwrap())
            .and_then(|s| s.validate())
            .is_err()
    );
    let px = json!({"kind":"pixels","value":4});
    let live = json!({"kind":"counter","slot":0,"mask":0});
    for alternate in [false, true] {
        let check = |axis: serde_json::Value, target: &str| {
            let mut code = inc.clone();
            let op = json!({"shift":{"x":live,"y":axis}});
            if alternate {
                code["branch"] =
                    json!({"expression":["eq:ok:0"],"otherwise":[{"op":op,"target":target}]});
            } else {
                code["op"] = op;
                code["target"] = json!(target);
            }
            valid(code, None)
        };
        assert!(check(px.clone(), "sun"));
        assert!(!check(px.clone(), "missing"));
        for bad in [
            json!({"kind":"pixels","value":10001}),
            json!({"kind":"counter","slot":0,"mask":2}),
            json!({"kind":"counter","slot":1,"mask":0}),
            json!({"kind":"rounded","slot":0,"method":"round"}),
            json!({"kind":"pixels","value":1,"slot":0}),
            json!(["pixels", 1]),
        ] {
            assert!(!check(bad.clone(), "sun"), "{bad}");
        }
    }
    for alternate in [false, true] {
        let check = |action: serde_json::Value, target: &str, public: bool| {
            let mut code = inc.clone();
            code["counters"][0]["public"] = json!(public);
            code["numbers"] = json!([{"name":"step","initial":[0,0]}]);
            let op = json!({"array":action});
            if alternate {
                code["branch"] =
                    json!({"expression":["eq:ok:0"],"otherwise":[{"op":op,"target":target}]});
            } else {
                code["op"] = op;
                code["target"] = json!(target);
            }
            valid(code, None)
        };
        let rev = json!({"kind":"reverse","mask":1,"number":false});
        assert!(check(rev.clone(), "ok", false));
        assert!(!check(rev.clone(), "missing", false));
        assert!(!check(rev, "ok", true));
        assert!(check(
            json!({"kind":"fillnumber","mask":1,"slot":255,"literal":[0,0],"read":0}),
            "step",
            false
        ));
        for bad in [
            json!({"kind":"reverse","mask":2,"number":false}),
            json!({"kind":"reverse","mask":0,"number":false}),
            json!({"kind":"reverse","mask":1,"number":true}),
            json!({"kind":"fillint","mask":1,"field":true,"operand":1,"read":0}),
            json!({"kind":"fillint","mask":1,"field":false,"operand":1,"read":1}),
            json!({"kind":"fillint","mask":0,"field":true,"operand":0,"read":1}),
            json!({"kind":"fillint","mask":1,"field":false,"operand":0,"read":0,"extra":1}),
        ] {
            assert!(!check(bad, "ok", false));
        }
        assert!(!check(
            json!({"kind":"fillnumber","mask":1,"slot":255,"literal":[2146435072u32,0],"read":0}),
            "step",
            false
        ));
        assert!(!check(json!({"kind":"empty","mask":1}), "unused", false));
    }
    let numeric = json!({"kind":"add","slot":255,"literal":[1072693248,0]});
    let declaration = json!({"name":"value","initial":[0,0]});
    let body = json!({"numbers":[declaration],"target":"value","op":{"numeric":numeric}});
    assert!(valid(body.clone(), Some(body.clone())));
    let position_ok = |op: serde_json::Value, id: &str| {
        let mut code = body.clone();
        code["op"] = op;
        code["target"] = json!(id);
        valid(code, None)
    };
    for op in [
        json!({"position":{"y":true,"value":numeric}}),
        json!({"readposition":{"y":false,"slot":0}}),
    ] {
        assert!(position_ok(op.clone(), "sun"));
        assert!(!position_ok(op, "unknown"));
    }
    for op in [
        json!({"readposition":{"y":false,"slot":1}}),
        json!({"readposition":{"slot":0}}),
        json!({"readposition":{"y":false,"slot":0,"extra":true}}),
        json!({"position":{"y":false}}),
        json!({"position":{"y":false,"value":{"kind":"round","slot":0,"literal":[0,0]}}}),
        json!({"position":{"y":false,"value":{"kind":"add","slot":1,"literal":[0,0]}}}),
        json!({"position":{"y":false,"value":{"kind":"set","slot":0,"literal":[0,0],"write":1}}}),
    ] {
        assert!(!position_ok(op.clone(), "sun"), "{op}");
    }
    for op in [json!({"alpha":numeric}), json!({"readalpha":0})] {
        assert!(position_ok(op.clone(), "basket"));
        assert!(!position_ok(op, "unknown"));
    }
    for op in [
        json!({"readalpha":1}),
        json!({"readalpha":-1}),
        json!({"alpha":{"kind":"floor","slot":0,"literal":[0,0]}}),
        json!({"alpha":{"kind":"set","slot":255,"literal":[0,0],"write":1}}),
    ] {
        assert!(!position_ok(op, "basket"));
    }
    for field in ["rotation", "scalex", "scaley"] {
        for op in [
            json!({"transform":{"field":field,"value":numeric}}),
            json!({"readtransform":{"field":field,"slot":0}}),
        ] {
            assert!(position_ok(op.clone(), "basket"));
            assert!(!position_ok(op, "missing"));
        }
    }
    for op in [
        json!({"readtransform":{"field":"rotation","slot":1}}),
        json!({"readtransform":{"field":"skew","slot":0}}),
        json!({"readtransform":{"field":{"rotation":null},"slot":0}}),
        json!({"transform":{"field":"rotation","extra":0,"value":numeric}}),
        json!({"transform":{"field":"scaleX","value":numeric}}),
        json!({"transform":{"field":"scalex","value":{"kind":"round","slot":0,"literal":[0,0]}}}),
        json!({"transform":{"field":"scaley","value":{"kind":"set","slot":0,"literal":[0,0],"write":1}}}),
    ] {
        assert!(!position_ok(op.clone(), "sun"), "{op}");
    }
    let field = json!({"kind":"field","slot":0,"mask":0});
    let compare_number = |term: &str, bounded: bool| {
        let mut program = body.clone();
        program["counters"] = inc["counters"].clone();
        if bounded {
            program["bounds"] = json!([{"mask":1,"length":0,"number":true}]);
            program["op"] = json!({"array":{"kind":"reverse","number":true,"mask":1}});
        }
        program["branch"] = json!({"expression":[term],"guard":true,"otherwise":[]});
        valid(program, None)
    };
    for term in [
        "num:gt:value:0:1",
        "num:eq:value:value",
        "num:ne:value:2147483648:0",
    ] {
        assert!(compare_number(term, false), "{term}");
        assert!(!compare_number(term, true), "{term}");
    }
    for bad in [
        "num:gt:value:00:1",
        "num:lt:value:2146435072:0",
        "num:lt:value:2146435072:1",
        "num:lt:value:1:2:3",
        "num:xx:value:0:0",
        "num:gt:value:ok",
        "num:eq:ok:value",
        "num:ge:missing:0:0",
    ] {
        assert!(!compare_number(bad, false), "{bad}");
    }
    let mut expr = body.clone();
    expr["op"]["numeric"] = json!({"kind":"set","slot":254,"literal":[0,0]});
    expr["formulas"] = json!([[field,field,{"kind":"mul"}]]);
    assert!(valid(expr.clone(), None));
    for bad in [
        json!([]),
        json!([[]]),
        json!([[field, field]]),
        json!([[{"kind":"neg"}]]),
        json!([[{"kind":"abs"}]]),
        json!([[field,{"kind":"abs","value":1}]]),
        json!([[field,{"kind":"min"}]]),
        json!([[field,{"kind":"max"}]]),
        json!([[field,{"kind":"div"}]]),
        json!([[{"kind":"field","slot":254,"mask":0}]]),
        json!([[{"kind":"field","slot":1,"mask":0}]]),
        json!([[{"kind":"literal","value":[2146435072u32,0]}]]),
        json!([[field,{"kind":"neg","extra":0}]]),
        json!([vec![field.clone(); 65]]),
    ] {
        let mut code = expr.clone();
        code["formulas"] = bad;
        assert!(!valid(code, None));
    }
    for size in [255, 256] {
        let mut steps = vec![json!({"kind":"abs"}); size];
        steps[0] = field.clone();
        let mut code = expr.clone();
        code["formulas"] = json!([steps]);
        assert_eq!(valid(code, None), size == 255);
    }
    let mut masked = expr.clone();
    masked["counters"] = inc["counters"].clone();
    masked["bounds"] = json!([{"mask":1,"number":true,"length":0}]);
    masked["op"] = json!({"numeric":{"kind":"round","slot":254,"literal":[0,0]}});
    masked["target"] = json!("result");
    masked["counters"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name":"result","initial":0}));
    assert!(!valid(masked.clone(), None));
    masked["formulas"] = json!([[{"kind":"field","slot":1,"mask":1}]]);
    assert!(valid(masked, None));
    expr["op"]["numeric"]["read"] = json!(1);
    assert!(!valid(expr, None));
    for bad in [
        json!([2146435072u32, 0]),
        json!([2146959360u32, 1]),
        json!([0, 0, 0]),
        json!([0]),
        json!(null),
    ] {
        let mut other = body.clone();
        other["numbers"][0]["initial"] = bad;
        assert!(!valid(other, None));
    }
    for other in [false, true] {
        let check = |op: serde_json::Value, target: &str| {
            let mut code = body.clone();
            code["counters"] = inc["counters"].clone();
            if other {
                code["branch"] =
                    json!({"expression":["eq:ok:0"],"otherwise":[{"target":target,"op":op}]});
            } else {
                code["op"] = op;
                code["target"] = json!(target);
            }
            valid(code, None)
        };
        let indexed = json!({"kind":"add","slot":0,"literal":[0,0],"read":1,"write":1});
        assert!(check(json!({"numeric":indexed}), "ok"));
        assert!(!check(json!({"numeric":indexed}), "value"));
        for (key, value) in [("read", 2), ("write", 2), ("slot", 255), ("slot", 1)] {
            let mut bad = indexed.clone();
            bad[key] = json!(value);
            assert!(!check(json!({"numeric":bad}), "ok"));
        }
        let movement = |mask: u32| json!({"shift":{"x":{"kind":"rounded","slot":0,"method":"ceil","mask":mask},"y":px}});
        assert!(check(movement(1), "sun"));
        assert!(!check(movement(2), "sun"));
    }
    let mut conflicting = body.clone();
    conflicting["numbers"][0]["initial"] = json!([2147483648u32, 0]);
    assert!(!valid(body.clone(), Some(conflicting)));
    let mut conflicting = inc.clone();
    conflicting["counters"][0]["name"] = json!("value");
    conflicting["target"] = json!("value");
    assert!(!valid(body.clone(), Some(conflicting)));
    for alternate in [false, true] {
        for (key, bad) in [
            ("kind", json!("ceil")),
            ("kind", json!("unknown")),
            ("slot", json!(1)),
            ("slot", json!(0)),
            ("literal", json!([2146435072u32, 0])),
            ("extra", json!(0)),
        ] {
            let mut op = numeric.clone();
            op[key] = bad;
            let mut code = body.clone();
            if alternate {
                code["branch"] = json!({"expression":["visible:sun"],"otherwise":[{"target":"value","op":{"numeric":op}}]});
            } else {
                code["op"] = json!({"numeric":op});
            }
            assert!(!valid(code, None));
        }
    }
    let listener = json!({"op":"show","target":"peak0"});
    for op in ["enable", "disable", "toggleenabled"] {
        let action = json!({"op":op,"target":"peak0"});
        assert!(valid(action.clone(), Some(listener.clone())));
        assert!(!valid(action.clone(), None));
        for missing in ["absent", "envelope", "peak0"] {
            let mut body = listener.clone();
            body["branch"] =
                json!({"expression":["enabled:sun"],"otherwise":[{"op":op,"target":missing}]});
            assert!(!valid(body, None));
        }
    }
    for name in ["peak0", "missing", "sun:extra", ""] {
        let mut body = listener.clone();
        body["branch"] = json!({"expression":["or","enabled:sun",format!("enabled:{name}")],"otherwise":[listener]});
        assert!(!valid(body.clone(), None));
        assert_eq!(valid(body, Some(listener.clone())), name == "peak0");
    }
    let mut moving = base.clone();
    let envelope = moving["objects"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|o| o["id"] == "envelope")
        .unwrap();
    envelope["code"] = json!({"op":"disable","target":"envelope"});
    assert!(
        Scene::parse(&serde_json::to_vec(&moving).unwrap())
            .and_then(|s| s.validate())
            .is_err()
    );
    for alternate in [true, false] {
        let check = |operand: serde_json::Value, public: bool| {
            let mut code = inc.clone();
            code["counters"][0]["public"] = json!(public);
            let op = json!({"indexed":operand});
            if alternate {
                code["branch"] =
                    json!({"expression":["eq:ok:0"],"otherwise":[{"op":op,"target":"ok"}]});
            } else {
                code["op"] = op;
            }
            valid(code, None)
        };
        let access =
            json!({"read":1,"write":0,"field":true,"operand":0,"add":true,"subtract":false});
        assert!(check(access.clone(), false));
        assert!(!check(access.clone(), true));
        for (key, value) in [
            ("read", json!(0)),
            ("write", json!(2)),
            ("read", json!(-1)),
            ("field", json!(false)),
            ("operand", json!(1)),
            ("operand", json!(-1)),
            ("subtract", json!(true)),
            ("unexpected", json!(false)),
        ] {
            let mut bad = access.clone();
            bad[key] = value;
            assert!(!check(bad, false));
        }
    }
    let visible = json!({"slot":0,"test":"lt","value":5});
    for alternate in [true, false] {
        let check = |operand: serde_json::Value, target: &str| {
            let mut code = inc.clone();
            let op = json!({"visibleif":operand});
            if alternate {
                code["branch"] =
                    json!({"expression":["eq:ok:0"],"otherwise":[{"op":op,"target":target}]});
            } else {
                code["op"] = op;
                code["target"] = json!(target);
            }
            valid(code, None)
        };
        assert!(check(visible.clone(), "sun"));
        assert!(!check(visible.clone(), "missing"));
        for bad in [
            json!([0, "lt", 5]),
            json!({"slot":1,"test":"lt","value":5}),
            json!({"slot":0,"test":"lt","value":5,"other":1}),
            json!({"slot":0,"test":"lt"}),
            json!({"slot":0,"test":"unknown","value":5}),
            json!({"slot":0,"test":{"lt":null},"value":5}),
            json!({"slot":0,"test":"eq","value":2147483648_i64}),
            json!({"slot":false,"test":"eq","value":0}),
        ] {
            assert!(!check(bad.clone(), "sun"), "{bad}");
        }
    }
    let mut shown = inc.clone();
    shown["counters"][0]["public"] = json!(true);
    assert!(valid(shown.clone(), Some(shown.clone())));
    assert!(!valid(shown, Some(inc.clone())));
    for value in [json!(null), json!("true"), json!(1)] {
        let mut invalid = inc.clone();
        invalid["counters"][0]["public"] = value;
        assert!(!valid(invalid, None));
    }
    for op in [
        json!({"setint": i32::MIN}),
        json!({"addint": i32::MAX}),
        json!({"copyfield":0}),
        json!({"addfield":0}),
        json!({"subfield":0}),
    ] {
        let mut assign = inc.clone();
        assign["op"] = op;
        assert!(valid(assign.clone(), None));
        assign["target"] = json!("sun");
        assert!(!valid(assign, None));
    }
    for op in [
        json!({"copyfield":1}),
        json!({"addfield":255}),
        json!({"subfield":-1}),
        json!({"copyfield":0.5}),
        json!({"addfield":"0"}),
        json!({"subfield":256}),
        json!({"copyfield":0,"addfield":0}),
        json!({"copyfield":null}),
        json!({"setint": true}),
        json!({"addint": "3"}),
        json!({"addint": 1.5}),
        json!({"setint": 2147483648_i64}),
        json!({"addint": -2147483649_i64}),
        json!({"addint": 2, "setint": 3}),
        json!({"moveby":{"dx":1,"dy":2},"setint":3}),
        json!({"setint": null}),
        json!("addint"),
        json!({}),
    ] {
        let mut bad = inc.clone();
        bad["op"] = op.clone();
        assert!(!valid(bad, None));
        let mut bad = inc.clone();
        bad["branch"] = json!({"expression":["eq:ok:0"],"otherwise":[{"op":op,"target":"ok"}]});
        assert!(!valid(bad, None));
    }
    assert!(!valid(inc.clone(), Some(good.clone())));
    let mut conflict = inc.clone();
    conflict["counters"][0]["initial"] = json!(1);
    assert!(!valid(inc.clone(), Some(conflict)));
    for fields in [
        json!([]),
        json!([counter, counter]),
        json!([["ok", 1]]),
        json!([{"name":"ok","initial":true}]),
        json!([{"name":"ok","initial":2147483648_i64}]),
        json!(null),
    ] {
        let mut bad = inc.clone();
        bad["counters"] = fields;
        assert!(!valid(bad, None));
    }
    for term in [
        "eq:ok:0",
        "ge:ok:-2147483648",
        "ge:ok:2147483648",
        "eq:ok:+1",
        "ge:bad:1",
        "eq:ok:1:2",
        "flag:ok",
        "eq:ok:01",
        "eqfield:ok:ok",
        "gefield:ok:ok",
        "eqfield:ok",
        "eqfield:ok:unknown",
        "gefield:bad:ok",
        "eqfield:ok:ok:ok",
        "gefield::ok",
        "eqfield:ok:1",
    ] {
        let mut branch = inc.clone();
        branch["branch"] = json!({"expression":[term],"otherwise":[{"op":"zero","target":"ok"}]});
        assert_eq!(
            valid(branch, None),
            matches!(
                term,
                "eq:ok:0" | "ge:ok:-2147483648" | "eqfield:ok:ok" | "gefield:ok:ok"
            ),
            "{term}"
        );
    }
    assert!(valid(good.clone(), Some(good.clone())));
    let conflict = json!({"op":"flip","target":"ok","flags":[{"name":"ok","initial":false}]});
    assert!(!valid(good.clone(), Some(conflict)));
    for name in [
        "true",
        "false",
        "class",
        "Sprite",
        "MouseEvent",
        "private",
        "null",
        "return",
        "this",
        "var",
    ] {
        assert!(!valid(
            json!({"op":"flip","target":name,"flags":[{"name":name,"initial":false}]}),
            None
        ));
    }
    let mut many = good.clone();
    many["flags"] = json!(
        (0..32)
            .map(|n| json!({"name":format!("b{n}"),"initial":true}))
            .collect::<Vec<_>>()
    );
    many["target"] = json!("b0");
    assert!(valid(many.clone(), None));
    assert!(!valid(many, Some(good.clone())));
    for value in [
        json!(null),
        json!([]),
        json!([flag, flag]),
        json!([["ok", true]]),
        json!([{"name":"ok","initial":1}]),
        json!([{"name":"ok","initial":null}]),
        json!([{"name":"ok"}]),
        json!([{"name":"ok","initial":true,"extra":42}]),
        json!([flag,{"name":"0foo","initial":true}]),
    ] {
        let mut bad = good.clone();
        bad["flags"] = value;
        assert!(!valid(bad, None));
    }
    let call = json!({"op":"settrue","target":"ok"});
    for branch in [
        json!({"flag":"missing","otherwise":[call]}),
        json!({"flag":"ok","playing":"envelope","otherwise":[call]}),
        json!({"flag":null,"playing":"envelope","otherwise":[call]}),
        json!({"flag":"ok","otherwise":[{"op":"flip","target":"unknown"}]}),
    ] {
        let mut bad = good.clone();
        bad["branch"] = branch;
        assert!(!valid(bad, None));
    }
}

#[test]
fn validate_timing_weights() {
    let mut doc: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../../examples/orbit.vplay")).unwrap();
    let index = doc["objects"]
        .as_array()
        .unwrap()
        .iter()
        .position(|o| o["id"] == "probe")
        .unwrap();
    for weights in [
        "[]",
        "null",
        "[1,1]",
        "[1,1,1,1,1]",
        "[0,2,1,1]",
        "[1,1,1,101]",
        "[1,-1,2,3]",
        "[1,2.5,3,4]",
    ] {
        doc["objects"][index]["motion"]["weights"] = serde_json::from_str(weights).unwrap();
        assert!(
            Scene::parse(&serde_json::to_vec(&doc).unwrap())
                .and_then(|s| s.validate())
                .is_err(),
            "{weights}"
        );
    }
}

#[test]
fn motion_easing_format() {
    let old = r#"{"delta":{"x":5,"y":10},"period_ms":500,"playing":true}"#;
    let mut m: Motion = serde_json::from_str(old).unwrap();
    assert_eq!(m.easing, Easing::Smooth);
    assert_eq!(serde_json::to_string(&m).unwrap(), old);
    m.easing = Easing::Linear;
    let mut value = serde_json::to_value(&m).unwrap();
    assert_eq!(value["easing"], "linear");
    assert_eq!(
        serde_json::from_value::<Motion>(value.clone())
            .unwrap()
            .easing,
        Easing::Linear
    );
    for bad in [
        serde_json::json!(null),
        serde_json::json!({"linear":null}),
        serde_json::json!({"smooth":null}),
        serde_json::json!("Linear"),
        serde_json::json!("unknown"),
        serde_json::json!(1),
    ] {
        value["easing"] = bad;
        assert!(serde_json::from_value::<Motion>(value.clone()).is_err());
    }
}

#[test]
fn bounded_source_reader() {
    let mut data = b"\xef\xbb\xbf".to_vec();
    data.extend_from_slice(br##"{"version":1,"background":"#123456","objects":[]}"##);
    data.resize(2_000_000, b' ');
    assert!(Scene::read_from(data.as_slice()).is_ok());
    data.extend_from_slice(b"  ");
    let mut reader = std::io::Cursor::new(data);
    assert!(matches!(Scene::read_from(&mut reader),Err(message) if message.contains("2 MB")));
    assert_eq!(reader.position(), 2_000_001);
}

#[test]
fn closed_path_wire_contract() {
    use vetorim_core::ClosedPath;
    let source = "[[0,0,0,0,5000,0],[10000,0,7500,0,10000,0],[0,10000,0,10000,0,10000]]";
    let path: ClosedPath = serde_json::from_str(source).unwrap();
    assert_eq!(serde_json::to_string(&path).unwrap(), source);
    assert_eq!(serde_json::from_str::<ClosedPath>(source).unwrap(), path);
    for row in [
        "null",
        "{}",
        "[0,0]",
        "[0,0,0,0,0,0,0]",
        "[0,0,0,0,1.5,0]",
        "[0,0,-1,0,0,0]",
        "[0,0,0,0,0,10001]",
    ] {
        assert!(
            serde_json::from_str::<ClosedPath>(&source.replace("[0,0,0,0,5000,0]", row)).is_err()
        );
    }
}

#[test]
fn path_scene_contract() {
    let mut scene = Scene::parse(include_bytes!("../../../examples/harbor.json")).unwrap();
    scene.validate().unwrap();
    assert!(Scene::parse(&scene.encoded().unwrap()).unwrap() == scene);
    let row = "[[0,0,0,0,0,0],[0,10000,0,10000,0,10000],[10000,0,10000,0,10000,0]]";
    for malformed in [
        r#"{"rect":null}"#.to_owned(),
        r#""path""#.to_owned(),
        "{}".to_owned(),
        format!(r#"{{"path":{row},"path":{row}}}"#),
        format!(r#"{{"path":{row},"extra":1}}"#),
        format!(r#"{{"path":[{row}]}}"#),
    ] {
        assert!(serde_json::from_str::<Shape>(&malformed).is_err());
    }
    let mut part = scene.objects.pop().unwrap();
    let Shape::Path(ref path) = part.shape else {
        panic!()
    };
    let mut knots = path.knots().to_vec();
    for knot in &mut knots {
        knot.incoming = knot.anchor;
        knot.outgoing = knot.anchor;
    }
    for i in 0..knots.len() {
        let a = knots[i].anchor;
        let b = knots[(i + 1) % knots.len()].anchor;
        knots[i].outgoing = Point {
            x: (a.x + b.x) / 2,
            y: (a.y + b.y) / 2,
        };
    }
    part.shape = Shape::Path(vetorim_core::ClosedPath::new(knots).unwrap());
    scene.objects.clear();
    for i in 0..342 {
        part.id = format!("part{i}");
        scene.objects.push(part.clone());
    }
    assert!(scene.validate().unwrap_err().contains("32768"));
    scene.objects.pop();
    scene.validate().unwrap();
}

#[test]
fn opacity_requires_integer_percent_and_omits_default() {
    let text = include_str!("../../../examples/glass.json");
    for bad in ["null", "true", "-1", "50.5", "101", "256", r#""60""#] {
        let invalid = text.replace("60}", &format!("{bad}}}"));
        assert!(
            Scene::parse(invalid.as_bytes())
                .and_then(|s| s.validate())
                .is_err(),
            "{bad}"
        );
    }
    let mut scene = Scene::parse(text.as_bytes()).unwrap();
    scene.objects[0].opacity = 100;
    scene.objects[1].opacity = 0;
    let bytes = serde_json::to_vec(&scene).unwrap();
    assert_eq!(
        std::str::from_utf8(&bytes)
            .unwrap()
            .matches("opacity")
            .count(),
        1
    );
    assert!(Scene::parse(&bytes).unwrap() == scene);
}

#[test]
fn gradient_requires_axis_and_rgb_end() {
    let scene = include_str!("../../../examples/prism.json");
    let gradient = r##"{"axis":"horizontal","end":"#A028F0"}"##;
    assert!(scene.contains(gradient));
    let compiled = include_str!("../../../examples/balloon.vplay");
    assert!(Scene::parse(compiled.as_bytes()).is_ok());
    for malformed in [
        r##"["horizontal","#112233"]"##,
        r##"{"axis":{"horizontal":null},"end":"#112233"}"##,
        r##"{"axis":"vertical","axis":"horizontal","end":"#112233"}"##,
    ] {
        {
            let invalid =
                compiled.replacen(r#""id":"#, &format!(r#""gradient":{malformed},"id":"#), 1);
            assert_ne!(invalid, compiled);
            assert!(Scene::parse(invalid.as_bytes()).is_err());
        }
        let invalid = scene.replace(gradient, malformed);
        assert!(Scene::parse(invalid.as_bytes()).is_err());
    }
    for bad in [
        "null",
        "{}",
        r#"{"axis":"vertical"}"#,
        r##"{"axis":"diagonal","end":"#112233"}"##,
        r##"{"axis":"vertical","end":"#123"}"##,
        r##"{"axis":"vertical","end":"#112233","start":1}"##,
    ] {
        let invalid = scene.replace(gradient, bad);
        assert!(
            Scene::parse(invalid.as_bytes())
                .and_then(|s| s.validate())
                .is_err(),
            "{bad}"
        );
    }
}

#[test]
fn lettering_roundtrip_and_limits() {
    let mut scene = Scene::parse(include_bytes!("../../../examples/marquee.json")).unwrap();
    scene.validate().unwrap();
    let shape = &scene.objects[2].shape;
    assert_eq!(serde_json::to_string(shape).unwrap(), r#"{"text":"GO!"}"#);
    for bad in [
        r#"{"text":"A","text":"B"}"#,
        r#"{"text":"A","path":[]}"#,
        r#"{"text":null}"#,
        r#"{"text":" "}"#,
        r#"{"text":["A"]}"#,
        r#"{"text":"go"}"#,
    ] {
        assert!(serde_json::from_str::<Shape>(bad).is_err(), "{bad}");
    }
    for bad in ["", "   ", "A\nB", "\u{00E9}", "<script>", &"N".repeat(49)] {
        assert!(Lettering::try_from(bad.to_owned()).is_err());
    }
    let label =
        Lettering::try_from("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .,!?:+-/".to_owned()).unwrap();
    for [l, t, r, b] in label.spans() {
        assert!(0. <= l && l < r && r <= 1. && 0. <= t && t < b && b <= 1.);
    }
    scene.objects[2].shape = Shape::Text(Lettering::try_from("M".repeat(48)).unwrap());
    scene.validate().unwrap();
    for n in 0..16 {
        let mut o = scene.objects[2].clone();
        o.id = format!("label{n}");
        scene.objects.push(o);
    }
    assert!(scene.validate().unwrap_err().contains("32768"));
}

#[test]
fn opacity_keys_validation() {
    let mut m = serde_json::json!({"period_ms":2000,"playing":true,"delta":{"x":0,"y":0}});
    let legacy: Motion = serde_json::from_value(m.clone()).unwrap();
    assert!(legacy.opacity_keys.is_empty() && serde_json::to_value(legacy).unwrap() == m);
    for bad in [
        "null",
        "[]",
        "[null]",
        "[[1]]",
        "[[1,2,3]]",
        "[[5.5,50]]",
        "[[-1,25]]",
        "[[1,101]]",
        "[[0,20]]",
        "[[1000,50]]",
        "[[4,20],[4,40]]",
        "[[999,0],[1,2]]",
    ] {
        m["opacity_keys"] = serde_json::from_str(bad).unwrap();
        assert!(
            !serde_json::from_value::<Motion>(m.clone()).is_ok_and(|t| t.valid_opacity_keys()),
            "{bad}"
        );
    }
    let mut scene = Scene::parse(include_bytes!("../../../examples/pulse.json")).unwrap();
    scene.objects[0].motion.as_mut().unwrap().opacity_keys = (1..=32).map(|i| [i, 50]).collect();
    scene.validate().unwrap();
    scene.objects[0]
        .motion
        .as_mut()
        .unwrap()
        .opacity_keys
        .push([999, 100]);
    assert!(scene.validate().unwrap_err().contains("opacity keys"));
}

#[test]
fn rotation_keys_validation() {
    let mut m = serde_json::json!({"period_ms":2000,"playing":true,"delta":{"x":0,"y":0}});
    let legacy: Motion = serde_json::from_value(m.clone()).unwrap();
    assert!(legacy.rotation_keys.is_empty() && serde_json::to_value(legacy).unwrap() == m);
    for bad in [
        "null",
        "[]",
        "[null]",
        "[[1]]",
        "[[1,2,3]]",
        "[[5.5,50]]",
        "[[-1,25]]",
        "[[1,3601]]",
        "[[1,-3601]]",
        "[[1,-1.5]]",
        "[[0,20]]",
        "[[1000,50]]",
        "[[4,20],[4,40]]",
        "[[999,0],[1,2]]",
    ] {
        m["rotation_keys"] = serde_json::from_str(bad).unwrap();
        assert!(
            !serde_json::from_value::<Motion>(m.clone()).is_ok_and(|t| t.valid_rotation_keys()),
            "{bad}"
        );
    }
    let mut scene = Scene::parse(include_bytes!("../../../examples/rotor.json")).unwrap();
    scene.objects[0].motion.as_mut().unwrap().rotation_keys =
        (1..=32).map(|i| [i, -3600]).collect();
    scene.validate().unwrap();
    scene.objects[0]
        .motion
        .as_mut()
        .unwrap()
        .rotation_keys
        .push([999, 100]);
    assert!(scene.validate().unwrap_err().contains("rotation keys"));
}

#[test]
fn shape_tween_validation() {
    let scene = Scene::parse(include_bytes!("../../../examples/swell.json")).unwrap();
    let poses = scene.validated_poses().unwrap();
    assert_eq!(poses[2].len(), 65);
    assert!(poses[0].is_empty());
    assert_eq!(poses[2][32].knots()[0].anchor.y, 5000);
    assert_eq!(poses[2][32].knots()[0].outgoing.y, 5000);
    assert_eq!(poses[2][16].knots()[1].incoming.y, 2500);
    assert_eq!(poses[2][64].contour()[16], (0.5, 0.9));
    let mut bad = scene.clone();
    bad.objects[2].shape = Shape::Rect;
    assert!(bad.validate().unwrap_err().contains("requires a path"));
    let square =
        [(0, 0), (10000, 0), (10000, 10000), (0, 10000)].map(|(x, y)| Knot::corner(Point { x, y }));
    bad.objects[2].shape = Shape::Path(ClosedPath::new(square.to_vec()).unwrap());
    bad.objects[2].motion.as_mut().unwrap().shape_target =
        Some(ClosedPath::new(square[..3].to_vec()).unwrap());
    assert!(bad.validate().unwrap_err().contains("equal knot"));
    let mut target = square;
    target.rotate_left(2);
    bad.objects[2].motion.as_mut().unwrap().shape_target =
        Some(ClosedPath::new(target.to_vec()).unwrap());
    assert!(bad.validate().unwrap_err().contains("shape step 32"));
    let mut data = serde_json::to_value(&scene).unwrap();
    for value in [
        serde_json::Value::Null,
        serde_json::json!([]),
        serde_json::json!([[0, 0]]),
    ] {
        data["objects"][2]["motion"]["shape_target"] = value;
        assert!(serde_json::from_value::<Scene>(data.clone()).is_err());
    }
    let mut full = scene.clone();
    for n in 0..14 {
        let mut wave = scene.objects[2].clone();
        wave.id = format!("wave{n}");
        full.objects.push(wave);
    }
    assert!(full.validate().unwrap_err().contains("32768"));
}
