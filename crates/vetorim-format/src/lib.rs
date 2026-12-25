use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::File,
    io::{Read, Write},
    path::Path,
};
use vetorim_bytecode::{Op, Program};
pub use vetorim_core::{Arrow, Easing, Point, Shape};
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub version: u32,
    pub background: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_limit_ms: Option<u32>,
    pub objects: Vec<Object>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Object {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    pub shape: Shape,
    pub pos: Point,
    pub size: Point,
    pub color: String,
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
fn read_weights<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
    let weights = Vec::<u8>::deserialize(deserializer)?;
    if weights.is_empty() {
        return Err(serde::de::Error::custom("omit weights for equal timing"));
    }
    Ok(weights)
}
impl Motion {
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
impl Scene {
    pub fn read(path: impl AsRef<Path>) -> Result<Self, String> {
        let mut bytes = Vec::new();
        File::open(path)
            .and_then(|f| f.take(2_000_001).read_to_end(&mut bytes))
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
    pub fn compile(
        &self,
        compiler: impl Fn(&str) -> Result<Program, String>,
    ) -> Result<Self, String> {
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
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 || self.objects.len() > 512 {
            return Err("expected version 1 and at most 512 objects".into());
        }
        rgb(&self.background)?;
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
        let mut keys = HashSet::new();
        let mut ids = HashSet::new();
        for o in &self.objects {
            if !valid_id(&o.id) || !ids.insert(&o.id) {
                return Err(format!("invalid or duplicate ID: {}", o.id));
            }
            rgb(&o.color)?;
            if !bounded(o.pos) || !bounded(o.size) || o.size.x <= 0 || o.size.y <= 0 {
                return Err(format!("{}: invalid geometry", o.id));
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
                if o.code.is_none() {
                    return Err(format!("{}: key requires an action", o.id));
                }
            }
            if o.on_click.is_some() {
                return Err("compile the project before playback".into());
            }
            if let Some(program) = &o.code {
                for (index, (op, target)) in program.instructions().enumerate() {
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
            while let Some(p) = parents[node] {
                if remaining == 0 {
                    return Err(format!("{}: parent cycle", self.objects[node].id));
                }
                remaining -= 1;
                node = p;
            }
        }
        Ok(())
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
