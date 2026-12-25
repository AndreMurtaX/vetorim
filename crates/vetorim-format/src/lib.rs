use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::File,
    io::{Read, Write},
    path::Path,
};
use vetorim_bytecode::Instruction;
pub use vetorim_core::{Point, Shape};
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub version: u32,
    pub background: String,
    pub objects: Vec<Object>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Object {
    pub id: String,
    pub shape: Shape,
    pub pos: Point,
    pub size: Point,
    pub color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion: Option<Motion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_click: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<Instruction>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Motion {
    pub delta: Point,
    pub period_ms: u32,
    pub playing: bool,
}
pub fn rgb(s: &str) -> Result<u32, String> {
    s.strip_prefix('#')
        .filter(|v| v.len() == 6 && v.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|v| u32::from_str_radix(v, 16).ok())
        .ok_or_else(|| format!("cor inválida {s}, use #RRGGBB"))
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
            return Err("limite de 2 MB".into());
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
            return Err("limite de 2 MB".into());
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
        compiler: impl Fn(&str) -> Result<Instruction, String>,
    ) -> Result<Self, String> {
        let mut result = self.clone();
        for o in &mut result.objects {
            if o.code.is_some() {
                return Err(format!("{}: code reservado ao Player", o.id));
            }
            if let Some(script) = o.on_click.take() {
                o.code = Some(compiler(&script).map_err(|e| format!("{}: {e}", o.id))?)
            }
        }
        result.validate()?;
        Ok(result)
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 || self.objects.len() > 512 {
            return Err("esperada versão 1 e até 512 objetos".into());
        }
        rgb(&self.background)?;
        let mut ids = HashSet::new();
        for o in &self.objects {
            if o.id.is_empty()
                || o.id.len() > 64
                || !o.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                || !ids.insert(&o.id)
            {
                return Err(format!("id inválido ou duplicado: {}", o.id));
            }
            rgb(&o.color)?;
            if !bounded(o.pos) || !bounded(o.size) || o.size.x <= 0 || o.size.y <= 0 {
                return Err(format!("{}: geometria inválida", o.id));
            }
            if let Some(m) = &o.motion
                && (!bounded(m.delta) || !(100..=3600000).contains(&m.period_ms))
            {
                return Err(format!("{}: movimento inválido", o.id));
            }
            if o.on_click.is_some() {
                return Err("compile o projeto antes de executar".into());
            }
            if let Some(i) = &o.code
                && !self
                    .objects
                    .iter()
                    .any(|t| t.id == i.target && t.motion.is_some())
            {
                return Err(format!("{}: alvo {} ausente ou sem motion", o.id, i.target));
            }
        }
        Ok(())
    }
}
