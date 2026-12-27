use serde::{Deserialize, Serialize};

/// Link-time controller output. Arrow names use the portable scene spelling.
#[derive(Debug, Default)]
pub struct ScriptBindings {
    pub check_marks: std::collections::BTreeMap<String, String>,
    pub inputs: std::collections::BTreeMap<String, String>,
    pub sliders: std::collections::BTreeMap<String, String>,
    pub combo_boxes: std::collections::BTreeMap<String, (String, String)>,
    pub radio_groups: Vec<Vec<String>>,
    pub labels: Vec<String>,
    pub images: Vec<String>,
    pub sounds: Vec<String>,
    pub videos: Vec<String>,
    pub scene_groups: Vec<String>,
    pub programs: std::collections::HashMap<String, Program>,
    pub arrows: std::collections::BTreeMap<String, &'static str>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase", try_from = "String")]
pub enum IntTest {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
impl TryFrom<String> for IntTest {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "eq" => Ok(Self::Eq),
            "ne" => Ok(Self::Ne),
            "lt" => Ok(Self::Lt),
            "le" => Ok(Self::Le),
            "gt" => Ok(Self::Gt),
            "ge" => Ok(Self::Ge),
            _ => Err("unknown integer comparison"),
        }
    }
}
impl IntTest {
    fn spelling(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "ne",
            Self::Lt => "lt",
            Self::Le => "le",
            Self::Gt => "gt",
            Self::Ge => "ge",
        }
    }
    pub fn matches<T: PartialOrd>(self, left: T, right: T) -> bool {
        match self {
            Self::Eq => left == right,
            Self::Ne => left != right,
            Self::Lt => left < right,
            Self::Le => left <= right,
            Self::Gt => left > right,
            Self::Ge => left >= right,
        }
    }
}

/// Big-endian word pair keeps all significand bits in JSON and JavaScript.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Binary64(pub [u32; 2]);
impl Binary64 {
    pub fn encode(n: f64) -> Self {
        let bits = n.to_bits();
        Self([(bits >> 32) as u32, bits as u32])
    }
    pub fn value(self) -> f64 {
        f64::from_bits((u64::from(self.0[0]) << 32) | u64::from(self.0[1]))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct NumberField {
    pub name: String,
    pub initial: Binary64,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase", try_from = "String")]
pub enum Calculation {
    Set,
    Add,
    Sub,
    Mul,
    Div,
    Round,
    Floor,
    Ceil,
}
impl TryFrom<String> for Calculation {
    type Error = &'static str;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        Ok(match s.as_str() {
            "set" => Self::Set,
            "add" => Self::Add,
            "sub" => Self::Sub,
            "mul" => Self::Mul,
            "div" => Self::Div,
            "round" => Self::Round,
            "floor" => Self::Floor,
            "ceil" => Self::Ceil,
            _ => return Err("unknown Number operation"),
        })
    }
}
impl Calculation {
    pub fn converts(self) -> bool {
        matches!(self, Self::Round | Self::Floor | Self::Ceil)
    }
    pub fn to_int(self, n: f64) -> Option<i32> {
        let result = match self {
            Self::Round if n.fract() == -0.5 => n.ceil(),
            Self::Round => n.round(),
            Self::Floor => n.floor(),
            Self::Ceil => n.ceil(),
            _ => return None,
        };
        (result >= i32::MIN as f64 && result <= i32::MAX as f64).then_some(result as i32)
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Numeric {
    pub kind: Calculation,
    /// 255 selects the literal. Field references require a zero literal.
    pub slot: u8,
    pub literal: Binary64,
    #[serde(default, skip_serializing_if = "zero_mask")]
    pub read: u32,
    #[serde(default, skip_serializing_if = "zero_mask")]
    pub write: u32,
}
fn zero_mask(mask: &u32) -> bool {
    *mask == 0
}
fn number_mask(mask: u32, p: &Program) -> bool {
    p.numbers().len() >= 32 || (mask >> p.numbers().len()) == 0
}
pub const FORMULA_SLOT: u8 = 254;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Step {
    Literal { value: Binary64 },
    Field { slot: u8, mask: u32 },
    Neg {},
    Abs {},
    Min {},
    Max {},
    Add {},
    Sub {},
    Mul {},
    Div {},
}
/// Inputs are finite. Total ordering puts negative zero before positive zero.
pub fn extremum(left: f64, right: f64, maximum: bool) -> f64 {
    if left.total_cmp(&right).is_gt() == maximum {
        left
    } else {
        right
    }
}
fn read_formulas<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Vec<Step>>, D::Error> {
    Vec::<Vec<Object<Step>>>::deserialize(d).map(|v| {
        v.into_iter()
            .map(|steps| steps.into_iter().map(|item| item.0).collect())
            .collect()
    })
}
fn number_source(slot: u8, mask: u32, p: &Program) -> bool {
    if slot == FORMULA_SLOT {
        return p.formulas().get(mask as usize).is_some();
    }
    if mask == 0 {
        usize::from(slot) < p.numbers().len()
    } else {
        number_mask(mask, p) && usize::from(slot) < p.counters().len()
    }
}
impl Numeric {
    pub fn field(kind: Calculation, slot: u8, read: u32) -> Self {
        Self {
            kind,
            slot,
            literal: Binary64([0, 0]),
            read,
            write: 0,
        }
    }
    pub fn constant(kind: Calculation, n: f64) -> Self {
        Self {
            kind,
            slot: u8::MAX,
            literal: Binary64::encode(n),
            read: 0,
            write: 0,
        }
    }
    fn valid(self, p: &Program) -> bool {
        if !number_mask(self.write, p) || (self.kind.converts() && self.write != 0) {
            return false;
        }
        if self.slot == u8::MAX {
            self.read == 0
                && !self.kind.converts()
                && self.literal.value().is_finite()
                && (self.kind != Calculation::Div || self.literal.value() != 0.0)
        } else {
            number_source(self.slot, self.read, p) && self.literal.0 == [0, 0]
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Axis {
    Pixels {
        value: i32,
    },
    Counter {
        slot: u8,
        mask: u32,
    },
    Rounded {
        slot: u8,
        method: Calculation,
        #[serde(default, skip_serializing_if = "zero_mask")]
        mask: u32,
    },
}
impl Axis {
    fn valid(self, program: &Program) -> bool {
        match self {
            Self::Pixels { value } => (-10000..=10000).contains(&value),
            Self::Counter { slot, mask } => {
                usize::from(slot) < program.counters().len()
                    && mask & !private_mask(program.counters()) == 0
            }
            Self::Rounded { slot, method, mask } => {
                method.converts() && number_source(slot, mask, program)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Bound {
    pub mask: u32,
    pub number: bool,
    pub length: u8,
}
fn read_bounds<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Bound>, D::Error> {
    Vec::<Object<Bound>>::deserialize(d).map(|v| v.into_iter().map(|item| item.0).collect())
}
/// The instruction target names the first selected slot, except for Empty.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum ArrayOp {
    Empty {},
    Take {
        mask: u32,
        number: bool,
    },
    Shrink {
        mask: u32,
        number: bool,
        clear: bool,
    },
    Reverse {
        mask: u32,
        number: bool,
    },
    FillInt {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        push: bool,
        mask: u32,
        field: bool,
        operand: i32,
        read: u32,
    },
    FillNumber {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        push: bool,
        mask: u32,
        slot: u8,
        literal: Binary64,
        read: u32,
    },
}
impl ArrayOp {
    fn valid(self, p: &Program, target: &str) -> bool {
        let (mask, number) = match self {
            Self::Empty {} => {
                return controller_identifier(target)
                    && !p.counters().iter().any(|c| c.name == target)
                    && !p.numbers().iter().any(|c| c.name == target)
                    && !p.flags().iter().any(|c| c.name == target)
                    && !p.texts().iter().any(|c| c.name == target);
            }
            Self::Take { mask, number } => {
                return p.bound(mask, number).is_some()
                    && if number {
                        p.numbers().iter().any(|field| field.name == target)
                    } else {
                        p.counters().iter().any(|field| field.name == target)
                    };
            }
            Self::Shrink { mask, number, .. } | Self::Reverse { mask, number } => (mask, number),
            Self::FillInt {
                push: _,
                mask,
                field,
                operand,
                read,
            } => {
                let op = Indexed {
                    write: mask,
                    field,
                    operand,
                    read,
                    add: false,
                    subtract: false,
                };
                if !op.valid(p.counters()) {
                    return false;
                }
                (mask, false)
            }
            Self::FillNumber {
                push: _,
                mask,
                slot,
                literal,
                read,
            } => {
                let op = Numeric {
                    kind: Calculation::Set,
                    write: mask,
                    slot,
                    literal,
                    read,
                };
                if !op.valid(p) {
                    return false;
                }
                (mask, true)
            }
        };
        if matches!(
            self,
            Self::Shrink { .. }
                | Self::FillNumber { push: true, .. }
                | Self::FillInt { push: true, .. }
        ) && p.bound(mask, number).is_none()
        {
            return false;
        }
        let first = mask.trailing_zeros() as usize;
        if number {
            number_mask(mask, p) && p.numbers().get(first).is_some_and(|c| c.name == target)
        } else {
            mask & !private_mask(p.counters()) == 0
                && p.counters().get(first).is_some_and(|c| c.name == target)
        }
    }
}

/// A nonzero mask selects private counter slots in ascending table order.
/// The corresponding field then supplies an index instead of the value.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Indexed {
    pub write: u32,
    pub read: u32,
    pub field: bool,
    pub operand: i32,
    pub add: bool,
    pub subtract: bool,
}

fn private_mask(counters: &[Counter]) -> u32 {
    counters
        .iter()
        .enumerate()
        .fold(0u32, |bits, (index, counter)| {
            if counter.public {
                bits
            } else {
                bits | (1 << index)
            }
        })
}
impl Indexed {
    fn valid(self, counters: &[Counter]) -> bool {
        let mask = self.read | self.write;
        let private = private_mask(counters);
        mask != 0
            && mask & !private == 0
            && !(self.add && self.subtract)
            && (self.field || self.read == 0)
            && (!self.field || (0..counters.len() as i32).contains(&self.operand))
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase", try_from = "String")]
pub enum TransformField {
    Rotation,
    ScaleX,
    ScaleY,
}
impl TryFrom<String> for TransformField {
    type Error = &'static str;
    fn try_from(name: String) -> Result<Self, Self::Error> {
        match name.as_str() {
            "rotation" => Ok(Self::Rotation),
            "scalex" => Ok(Self::ScaleX),
            "scaley" => Ok(Self::ScaleY),
            _ => Err("Invalid transform field"),
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Op {
    Transform {
        field: TransformField,
        value: Numeric,
    },
    ReadTransform {
        field: TransformField,
        slot: u8,
    },
    Repeat {
        span: u8,
        field: bool,
        limit: u8,
    },
    Text(TextWrite),
    Label(u8),
    TextLength(u8),
    Shift {
        x: Axis,
        y: Axis,
    },
    Array(ArrayOp),
    Position {
        y: bool,
        value: Numeric,
    },
    ReadPosition {
        y: bool,
        slot: u8,
    },
    Alpha(Numeric),
    ReadInput(u8),
    ReadSlider(u8),
    SetSlider(u8),
    ReadAlpha(u8),
    Numeric(Numeric),
    Indexed(Indexed),
    MoveBy {
        dx: i32,
        dy: i32,
    },
    SelectChoice,
    ActivateScene,
    PlayVideo,
    PauseVideo,
    ResetVideo,
    StartSound,
    StopSound,
    PlayTree,
    PauseTree,
    ResetTree,
    Play,
    Pause,
    Toggle,
    Reset,
    Reverse,
    Collect,
    SetTrue,
    SetFalse,
    Flip,
    Show,
    Hide,
    ToggleVisible,
    Enable,
    Disable,
    ToggleEnabled,
    Increment,
    Decrement,
    Zero,
    SetInt(i32),
    AddInt(i32),
    // Source slots are local to the enclosing program's ordered counter table.
    CopyField(u8),
    AddField(u8),
    SubField(u8),
    VisibleIf {
        slot: u8,
        test: IntTest,
        value: i32,
    },
}
// Retain the original string encoding for zero-argument instructions.
// Each operand-bearing instruction has exactly one object key.
impl<'de> Deserialize<'de> for Op {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Delta {
            dx: i32,
            dy: i32,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Visibility {
            slot: u8,
            test: IntTest,
            value: i32,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Transform {
            field: TransformField,
            value: Object<Numeric>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct ReadTransform {
            field: TransformField,
            slot: u8,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Position {
            y: bool,
            value: Object<Numeric>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct ReadPosition {
            y: bool,
            slot: u8,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Shift {
            x: Object<Axis>,
            y: Object<Axis>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Repeat {
            span: u8,
            field: bool,
            limit: u8,
        }
        struct Opcode;
        impl<'de> serde::de::Visitor<'de> for Opcode {
            type Value = Op;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("an opcode name or a single instruction object")
            }
            fn visit_str<E: serde::de::Error>(self, name: &str) -> Result<Op, E> {
                Op::try_from(name.to_owned()).map_err(E::custom)
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<Op, A::Error> {
                use serde::de::Error;
                let mut map = map;
                let op = match map.next_key::<String>()?.as_deref() {
                    Some("visibleif") => {
                        let Visibility { slot, test, value } =
                            map.next_value::<Object<Visibility>>()?.0;
                        Op::VisibleIf { slot, test, value }
                    }
                    Some("moveby") => {
                        let Delta { dx, dy } = map.next_value::<Object<Delta>>()?.0;
                        Op::move_by(dx, dy).map_err(A::Error::custom)?
                    }
                    Some("shift") => {
                        let Shift { x, y } = map.next_value::<Object<Shift>>()?.0;
                        Op::Shift { x: x.0, y: y.0 }
                    }
                    Some("repeat") => {
                        let Repeat { span, field, limit } = map.next_value::<Object<Repeat>>()?.0;
                        Op::Repeat { span, field, limit }
                    }
                    Some("text") => Op::Text(map.next_value::<Object<TextWrite>>()?.0),
                    Some("label") => Op::Label(map.next_value()?),
                    Some("textlength") => Op::TextLength(map.next_value()?),
                    Some("array") => Op::Array(map.next_value::<Object<ArrayOp>>()?.0),
                    Some("alpha") => Op::Alpha(map.next_value::<Object<Numeric>>()?.0),
                    Some("readinput") => Op::ReadInput(map.next_value()?),
                    Some("readslider") => Op::ReadSlider(map.next_value()?),
                    Some("setslider") => Op::SetSlider(map.next_value()?),
                    Some("readalpha") => Op::ReadAlpha(map.next_value()?),
                    Some("transform") => {
                        let Transform { field, value } = map.next_value::<Object<Transform>>()?.0;
                        Op::Transform {
                            field,
                            value: value.0,
                        }
                    }
                    Some("readtransform") => {
                        let ReadTransform { field, slot } =
                            map.next_value::<Object<ReadTransform>>()?.0;
                        Op::ReadTransform { field, slot }
                    }
                    Some("position") => {
                        let Position { y, value } = map.next_value::<Object<Position>>()?.0;
                        Op::Position { y, value: value.0 }
                    }
                    Some("readposition") => {
                        let ReadPosition { y, slot } = map.next_value::<Object<ReadPosition>>()?.0;
                        Op::ReadPosition { y, slot }
                    }
                    Some("numeric") => Op::Numeric(map.next_value::<Object<Numeric>>()?.0),
                    Some("indexed") => Op::Indexed(map.next_value::<Object<Indexed>>()?.0),
                    Some("setint") => Op::SetInt(map.next_value()?),
                    Some("addint") => Op::AddInt(map.next_value()?),
                    Some("copyfield") => Op::CopyField(map.next_value()?),
                    Some("addfield") => Op::AddField(map.next_value()?),
                    Some("subfield") => Op::SubField(map.next_value()?),
                    _ => return Err(A::Error::custom("unknown or empty instruction")),
                };
                if map.next_key::<String>()?.is_some() {
                    return Err(A::Error::custom("expected one instruction key"));
                }
                Ok(op)
            }
        }
        d.deserialize_any(Opcode)
    }
}
impl Op {
    pub fn move_by(dx: i32, dy: i32) -> Result<Self, &'static str> {
        if !(-10000..=10000).contains(&dx) || !(-10000..=10000).contains(&dy) {
            return Err("moveBy expects two offsets from -10000 to 10000");
        }
        Ok(Self::MoveBy { dx, dy })
    }
    pub fn writes_counter(self) -> bool {
        matches!(
            self,
            Self::Indexed(_)
                | Self::Repeat { .. }
                | Self::TextLength(_)
                | Self::Increment
                | Self::Decrement
                | Self::Zero
                | Self::SetInt(_)
                | Self::AddInt(_)
                | Self::CopyField(_)
                | Self::AddField(_)
                | Self::SubField(_)
        )
    }
    pub fn writes_flag(self) -> bool {
        matches!(self, Self::SetTrue | Self::SetFalse | Self::Flip)
    }
}
impl TryFrom<String> for Op {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "selectchoice" => Ok(Self::SelectChoice),
            "activatescene" => Ok(Self::ActivateScene),
            "playvideo" => Ok(Self::PlayVideo),
            "pausevideo" => Ok(Self::PauseVideo),
            "resetvideo" => Ok(Self::ResetVideo),
            "startsound" => Ok(Self::StartSound),
            "stopsound" => Ok(Self::StopSound),
            "playtree" => Ok(Self::PlayTree),
            "pausetree" => Ok(Self::PauseTree),
            "resettree" => Ok(Self::ResetTree),
            "settrue" => Ok(Self::SetTrue),
            "setfalse" => Ok(Self::SetFalse),
            "increment" => Ok(Self::Increment),
            "decrement" => Ok(Self::Decrement),
            "zero" => Ok(Self::Zero),
            "flip" => Ok(Self::Flip),
            "show" => Ok(Self::Show),
            "hide" => Ok(Self::Hide),
            "togglevisible" => Ok(Self::ToggleVisible),
            "enable" => Ok(Self::Enable),
            "disable" => Ok(Self::Disable),
            "toggleenabled" => Ok(Self::ToggleEnabled),
            _ => value.parse(),
        }
    }
}
impl std::str::FromStr for Op {
    type Err = &'static str;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "play" => Ok(Self::Play),
            "pause" => Ok(Self::Pause),
            "toggle" => Ok(Self::Toggle),
            "reset" => Ok(Self::Reset),
            "reverse" => Ok(Self::Reverse),
            "collect" => Ok(Self::Collect),
            _ => Err("expected play, pause, toggle, reset, reverse or collect"),
        }
    }
}
/// Shared identifier contract for typed source fields and bytecode declarations.
pub fn controller_identifier(id: &str) -> bool {
    id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && !(id.len() > 64
            || !id.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            || matches!(
                id,
                "public"
                    | "private"
                    | "class"
                    | "var"
                    | "function"
                    | "void"
                    | "MouseEvent"
                    | "Sprite"
                    | "MovieClip"
                    | "this"
                    | "if"
                    | "else"
                    | "return"
                    | "true"
                    | "false"
                    | "null"
                    | "new"
            ))
}
// A derived struct alone accepts positional arrays. Require named fields at
// each bytecode boundary while retaining duplicate and unknown field errors.
struct Object<T>(T);
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Named<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Named<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a bytecode object with named fields")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                map: A,
            ) -> Result<Self::Value, A::Error> {
                T::deserialize(serde::de::value::MapAccessDeserializer::new(map)).map(Object)
            }
        }
        d.deserialize_map(Named(std::marker::PhantomData))
    }
}
fn read_calls<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Instruction>, D::Error> {
    Vec::<Object<Instruction>>::deserialize(d).map(|items| items.into_iter().map(|v| v.0).collect())
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Instruction {
    pub op: Op,
    pub target: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Flag {
    pub name: String,
    pub initial: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Counter {
    pub name: String,
    pub initial: i32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub public: bool,
}
fn read_counters<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Counter>, D::Error> {
    Vec::<Object<Counter>>::deserialize(d).map(|v| v.into_iter().map(|item| item.0).collect())
}
fn read_flags<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Flag>, D::Error> {
    Vec::<Object<Flag>>::deserialize(d).map(|v| v.into_iter().map(|item| item.0).collect())
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NumberOperand {
    Field(String),
    Constant(Binary64),
}
/// A validated prefix expression uses only fixed operators and typed names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Term {
    And,
    Or,
    Not,
    Flag(String),
    Playing(String),
    Visible(String),
    Enabled(String),
    Overlap(String, String),
    TextEqual(String, String),
    TextMatches(String, String),
    Number(String, IntTest, NumberOperand),
    Equal(String, i32),
    AtLeast(String, i32),
    CountersEqual(String, String),
    CounterAtLeast(String, String),
}
impl TryFrom<String> for Term {
    type Error = &'static str;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.as_str() {
            "and" => Ok(Self::And),
            "or" => Ok(Self::Or),
            "not" => Ok(Self::Not),
            _ => match s.split_once(':') {
                Some((op @ ("texteq" | "textlit"), rest)) => {
                    let (id, rhs) = rest.split_once(':').ok_or("Invalid String comparison")?;
                    if op == "texteq" {
                        Ok(Self::TextEqual(id.into(), rhs.into()))
                    } else {
                        Ok(Self::TextMatches(id.into(), rhs.into()))
                    }
                }
                Some(("num", rest)) => {
                    let (test, values) = rest.split_once(':').ok_or("Missing Number comparison")?;
                    let test = IntTest::try_from(test.to_owned())?;
                    let (left, right) = values.split_once(':').ok_or("Missing Number operand")?;
                    if !controller_identifier(left) {
                        return Err("Invalid Number field");
                    }
                    let rhs = if let Some((hi, lo)) = right.split_once(':') {
                        let word = |s: &str| {
                            s.parse::<u32>()
                                .ok()
                                .filter(|n| n.to_string() == s)
                                .ok_or("Invalid Number word")
                        };
                        let n = Binary64([word(hi)?, word(lo)?]);
                        if !n.value().is_finite() {
                            return Err("Nonfinite comparison");
                        }
                        NumberOperand::Constant(n)
                    } else if controller_identifier(right) {
                        NumberOperand::Field(right.into())
                    } else {
                        return Err("Invalid Number operand");
                    };
                    Ok(Self::Number(left.into(), test, rhs))
                }
                Some((op @ ("eq" | "ge"), rest)) => {
                    let (id, literal) = rest.split_once(':').ok_or("Missing comparison literal")?;
                    let value = literal
                        .parse::<i32>()
                        .map_err(|_| "Invalid comparison literal")?;
                    if literal != value.to_string() {
                        return Err("Noncanonical comparison literal");
                    }
                    Ok(if op == "eq" {
                        Self::Equal(id.into(), value)
                    } else {
                        Self::AtLeast(id.into(), value)
                    })
                }
                Some((op @ ("eqfield" | "gefield"), ids)) => {
                    let (a, b) = ids.split_once(':').ok_or("Missing comparison field")?;
                    if !controller_identifier(a) || !controller_identifier(b) {
                        return Err("Invalid comparison field");
                    }
                    Ok(if op == "eqfield" {
                        Self::CountersEqual(a.into(), b.into())
                    } else {
                        Self::CounterAtLeast(a.into(), b.into())
                    })
                }
                Some(("overlap", ids)) => {
                    let (a, b) = ids.split_once(':').ok_or("Missing overlap operand")?;
                    Ok(Self::Overlap(a.into(), b.into()))
                }
                Some(("flag", id)) => Ok(Self::Flag(id.into())),
                Some(("enabled", id)) => Ok(Self::Enabled(id.into())),
                Some(("visible", id)) => Ok(Self::Visible(id.into())),
                Some(("playing", id)) => Ok(Self::Playing(id.into())),
                _ => Err("Invalid Boolean expression term"),
            },
        }
    }
}
impl From<Term> for String {
    fn from(term: Term) -> Self {
        match term {
            Term::And => "and".into(),
            Term::Or => "or".into(),
            Term::Not => "not".into(),
            Term::TextEqual(id, name) => format!("texteq:{id}:{name}"),
            Term::TextMatches(id, value) => format!("textlit:{id}:{value}"),
            Term::Number(id, test, rhs) => {
                let operand = match rhs {
                    NumberOperand::Field(name) => name,
                    NumberOperand::Constant(Binary64([hi, lo])) => format!("{hi}:{lo}"),
                };
                format!("num:{}:{id}:{operand}", test.spelling())
            }
            Term::Equal(id, n) => format!("eq:{id}:{n}"),
            Term::AtLeast(id, n) => format!("ge:{id}:{n}"),
            Term::CountersEqual(a, b) => format!("eqfield:{a}:{b}"),
            Term::CounterAtLeast(a, b) => format!("gefield:{a}:{b}"),
            Term::Flag(id) => format!("flag:{id}"),
            Term::Enabled(id) => format!("enabled:{id}"),
            Term::Visible(id) => format!("visible:{id}"),
            Term::Overlap(a, b) => format!("overlap:{a}:{b}"),
            Term::Playing(id) => format!("playing:{id}"),
        }
    }
}

pub enum Predicate {
    Expression(Vec<Term>),
    Playing(String),
    Flag(String),
}

fn read_name<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Branch {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_name"
    )]
    playing: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_name"
    )]
    flag: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_expression"
    )]
    expression: Option<Vec<Term>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    guard: bool,
    #[serde(deserialize_with = "read_calls")]
    otherwise: Vec<Instruction>,
}

fn read_expression<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Vec<Term>>, D::Error> {
    Vec::<Term>::deserialize(d).map(Some)
}

// Omission preserves the original unconditional contract. Explicit null is invalid.
fn read_branch<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Branch>, D::Error> {
    Object::<Branch>::deserialize(d).map(|v| Some(v.0))
}

/// Legacy code objects keep their first instruction at the top level.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct EncodedProgram {
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "read_texts"
    )]
    texts: Vec<TextField>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    literals: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "zero_mask",
        deserialize_with = "read_interval"
    )]
    every_ms: u32,
    #[serde(
        default,
        skip_serializing_if = "zero_mask",
        deserialize_with = "read_interval"
    )]
    at_frame: u32,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_label"
    )]
    frame_label: Option<String>,
    op: Op,
    target: String,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "read_calls"
    )]
    then: Vec<Instruction>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_branch"
    )]
    branch: Option<Branch>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "read_flags"
    )]
    flags: Vec<Flag>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "read_counters"
    )]
    counters: Vec<Counter>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "read_numbers"
    )]
    numbers: Vec<NumberField>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "read_bounds"
    )]
    bounds: Vec<Bound>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "read_formulas"
    )]
    formulas: Vec<Vec<Step>>,
}
pub const TEXT_BYTES: usize = 1024;
pub const TEXT_FIELDS: usize = 32;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TextWrite {
    pub slot: u8,
    pub literal: bool,
    pub append: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TextField {
    pub name: String,
    pub initial: String,
}
#[derive(Clone, Debug, Default)]
pub struct Storage {
    pub numbers: Vec<NumberField>,
    pub bounds: Vec<Bound>,
    pub formulas: Vec<Vec<Step>>,
    pub texts: Vec<TextField>,
    pub literals: Vec<String>,
}
fn read_texts<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<TextField>, D::Error> {
    Vec::<Object<TextField>>::deserialize(d).map(|v| v.into_iter().map(|item| item.0).collect())
}
fn read_label<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}
fn read_interval<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    std::num::NonZeroU32::deserialize(d).map(|v| v.get())
}
fn read_numbers<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<NumberField>, D::Error> {
    Vec::<Object<NumberField>>::deserialize(d).map(|v| v.into_iter().map(|item| item.0).collect())
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(try_from = "Object<EncodedProgram>")]
pub struct Program(EncodedProgram);
impl Program {
    pub const LIMIT: usize = 16;
    pub const NUMBER_LIMIT: usize = 32;
    pub const FORMULA_STEP_LIMIT: usize = 255;
    pub fn formulas(&self) -> &[Vec<Step>] {
        &self.0.formulas
    }
    fn valid_formulas(&self, ints: u32, nums: u32) -> bool {
        self.formulas().len() <= 64
            && self.formulas().iter().all(|steps| {
                if steps.len() > Self::FORMULA_STEP_LIMIT {
                    return false;
                }
                let mut depth = 0usize;
                for step in steps {
                    match *step {
                        Step::Literal { value } if value.value().is_finite() => depth += 1,
                        Step::Field { slot, mask }
                            if slot < 32 && number_source(slot, mask, self) =>
                        {
                            if mask == 0 {
                                if nums & (1 << slot) != 0 {
                                    return false;
                                }
                            } else if ints & (1 << slot) != 0
                                || (mask & nums != 0 && self.bound(mask, true).is_none())
                            {
                                return false;
                            }
                            depth += 1;
                        }
                        Step::Neg {} | Step::Abs {} if depth > 0 => {}
                        Step::Add {}
                        | Step::Sub {}
                        | Step::Mul {}
                        | Step::Div {}
                        | Step::Min {}
                        | Step::Max {}
                            if depth >= 2 =>
                        {
                            depth -= 1
                        }
                        _ => return false,
                    }
                    if depth > 64 {
                        return false;
                    }
                }
                depth == 1
            })
    }
    pub fn bounds(&self) -> &[Bound] {
        &self.0.bounds
    }
    pub fn bound(&self, mask: u32, number: bool) -> Option<&str> {
        self.bounds()
            .iter()
            .find(|b| b.mask == mask && b.number == number)
            .map(|b| self.counters()[usize::from(b.length)].name.as_str())
    }
    fn valid_access(&self, op: Op, target: &str, lengths: u32, ints: u32, nums: u32) -> bool {
        let mask_ok = |mask: u32, number: bool| {
            if number {
                mask & nums == 0 || self.bound(mask, true).is_some()
            } else {
                mask & (ints | lengths) == 0 || self.bound(mask, false).is_some()
            }
        };
        let protected = self
            .counters()
            .iter()
            .position(|c| c.name == target)
            .is_some_and(|s| (lengths | ints) & (1 << s) != 0);
        let protected_number = self
            .numbers()
            .iter()
            .position(|c| c.name == target)
            .is_some_and(|s| nums & (1 << s) != 0);
        // Never expose inactive cells by naming a backing slot directly.
        let readable = |slot: u8, cells: u32| slot < 32 && cells & (1 << slot) == 0;
        let int_source = |field: bool, operand: i32| {
            !field || u8::try_from(operand).is_ok_and(|slot| readable(slot, ints))
        };
        let number_source_ok = |slot: u8, mask: u32| {
            slot == FORMULA_SLOT
                || mask_ok(mask, true)
                    && (slot == u8::MAX || readable(slot, if mask == 0 { nums } else { ints }))
        };
        let axis_ok = |axis: Axis| match axis {
            Axis::Counter { mask, slot } => mask_ok(mask, false) && readable(slot, ints),
            Axis::Rounded { mask, slot, .. } => number_source_ok(slot, mask),
            Axis::Pixels { .. } => true,
        };
        match op {
            Op::Array(ArrayOp::FillInt {
                mask,
                read,
                field,
                operand,
                ..
            }) => int_source(field, operand) && mask_ok(mask, false) && mask_ok(read, false),
            Op::Array(ArrayOp::FillNumber {
                mask, read, slot, ..
            }) => mask_ok(mask, true) && number_source_ok(slot, read),
            Op::Array(ArrayOp::Take { .. }) => !protected && !protected_number,
            Op::Array(ArrayOp::Reverse { mask, number }) => mask_ok(mask, number),
            Op::ReadSlider(slot) => readable(slot, ints | lengths),
            Op::ReadTransform { slot, .. }
            | Op::ReadPosition { slot, .. }
            | Op::ReadAlpha(slot) => readable(slot, nums),
            Op::Transform { value, .. } | Op::Position { value, .. } | Op::Alpha(value) => {
                number_source_ok(value.slot, value.read)
            }
            Op::Shift { x, y } => axis_ok(x) && axis_ok(y),
            Op::Indexed(a) => {
                int_source(a.field, a.operand)
                    && mask_ok(a.read, false)
                    && mask_ok(a.write, false)
                    && !protected
            }
            Op::Numeric(n) => {
                number_source_ok(n.slot, n.read)
                    && mask_ok(n.write, true)
                    && !protected
                    && !protected_number
            }
            Op::CopyField(slot) | Op::AddField(slot) | Op::SubField(slot) => {
                readable(slot, ints) && !protected
            }
            Op::VisibleIf { slot, .. } => readable(slot, ints),
            _ => !op.writes_counter() || !protected,
        }
    }
    pub fn numbers(&self) -> &[NumberField] {
        &self.0.numbers
    }
    pub const COUNTER_LIMIT: usize = 32;
    pub const FLAG_LIMIT: usize = 32;
    pub const TERM_LIMIT: usize = 31;
    pub fn new(first: Instruction, then: Vec<Instruction>) -> Result<Self, String> {
        Self::controller(first, then, None, Vec::new())
    }
    pub fn controller(
        first: Instruction,
        then: Vec<Instruction>,
        condition: Option<(Predicate, Vec<Instruction>)>,
        flags: Vec<Flag>,
    ) -> Result<Self, String> {
        Self::with_counters(first, then, condition, flags, Vec::new())
    }
    pub fn counters(&self) -> &[Counter] {
        &self.0.counters
    }
    pub fn with_counters(
        first: Instruction,
        then: Vec<Instruction>,
        condition: Option<(Predicate, Vec<Instruction>)>,
        flags: Vec<Flag>,
        counters: Vec<Counter>,
    ) -> Result<Self, String> {
        Self::assemble(first, then, condition, flags, counters, false, Vec::new())
    }
    pub fn guarded(
        first: Instruction,
        then: Vec<Instruction>,
        test: Predicate,
        flags: Vec<Flag>,
        counters: Vec<Counter>,
    ) -> Result<Self, String> {
        Self::assemble(
            first,
            then,
            Some((test, Vec::new())),
            flags,
            counters,
            true,
            Vec::new(),
        )
    }
    pub fn assemble(
        first: Instruction,
        then: Vec<Instruction>,
        condition: Option<(Predicate, Vec<Instruction>)>,
        flags: Vec<Flag>,
        counters: Vec<Counter>,
        guard: bool,
        numbers: Vec<NumberField>,
    ) -> Result<Self, String> {
        Self::assemble_bounded(
            first,
            then,
            condition,
            flags,
            counters,
            guard,
            (numbers, Vec::new()),
        )
    }
    pub fn assemble_bounded(
        first: Instruction,
        then: Vec<Instruction>,
        condition: Option<(Predicate, Vec<Instruction>)>,
        flags: Vec<Flag>,
        counters: Vec<Counter>,
        guard: bool,
        storage: (Vec<NumberField>, Vec<Bound>),
    ) -> Result<Self, String> {
        Self::assemble_formulas(
            first,
            then,
            condition,
            flags,
            counters,
            guard,
            (storage.0, storage.1, Vec::new()),
        )
    }
    pub fn assemble_formulas(
        first: Instruction,
        then: Vec<Instruction>,
        condition: Option<(Predicate, Vec<Instruction>)>,
        flags: Vec<Flag>,
        counters: Vec<Counter>,
        guard: bool,
        storage: (Vec<NumberField>, Vec<Bound>, Vec<Vec<Step>>),
    ) -> Result<Self, String> {
        Self::assemble_storage(
            first,
            then,
            condition,
            flags,
            counters,
            guard,
            Storage {
                numbers: storage.0,
                bounds: storage.1,
                formulas: storage.2,
                ..Storage::default()
            },
        )
    }
    pub fn assemble_storage(
        first: Instruction,
        then: Vec<Instruction>,
        condition: Option<(Predicate, Vec<Instruction>)>,
        flags: Vec<Flag>,
        counters: Vec<Counter>,
        guard: bool,
        storage: Storage,
    ) -> Result<Self, String> {
        let Storage {
            numbers,
            bounds,
            formulas,
            texts,
            literals,
        } = storage;
        let branch = condition.map(|(test, otherwise)| {
            let (playing, flag, expression) = match test {
                Predicate::Playing(id) => (Some(id), None, None),
                Predicate::Flag(id) => (None, Some(id), None),
                Predicate::Expression(terms) => (None, None, Some(terms)),
            };
            Branch {
                playing,
                flag,
                expression,
                guard,
                otherwise,
            }
        });
        EncodedProgram {
            every_ms: 0,
            at_frame: 0,
            frame_label: None,
            texts,
            literals,
            op: first.op,
            target: first.target,
            then,
            branch,
            flags,
            counters,
            numbers,
            bounds,
            formulas,
        }
        .try_into()
    }
    pub fn texts(&self) -> &[TextField] {
        &self.0.texts
    }
    pub fn literals(&self) -> &[String] {
        &self.0.literals
    }
    pub fn flags(&self) -> &[Flag] {
        &self.0.flags
    }
    pub fn playing_target(&self) -> Option<&str> {
        self.0.branch.as_ref()?.playing.as_deref()
    }
    pub fn flag_target(&self) -> Option<&str> {
        self.0.branch.as_ref()?.flag.as_deref()
    }
    pub fn expression(&self) -> Option<&[Term]> {
        self.0.branch.as_ref()?.expression.as_deref()
    }
    pub fn overlap_targets(&self) -> impl Iterator<Item = &str> {
        self.expression()
            .unwrap_or_default()
            .iter()
            .filter_map(|term| match term {
                Term::Overlap(a, b) => Some([a.as_str(), b.as_str()]),
                _ => None,
            })
            .flatten()
    }
    pub fn enabled_conditions(&self) -> impl Iterator<Item = &str> {
        self.expression()
            .unwrap_or_default()
            .iter()
            .filter_map(|term| match term {
                Term::Enabled(id) => Some(id.as_str()),
                _ => None,
            })
    }
    pub fn visibility_conditions(&self) -> impl Iterator<Item = &str> {
        self.expression()
            .unwrap_or_default()
            .iter()
            .filter_map(|term| match term {
                Term::Visible(id) => Some(id.as_str()),
                _ => None,
            })
    }
    pub fn motion_conditions(&self) -> impl Iterator<Item = &str> {
        self.playing_target().into_iter().chain(
            self.expression()
                .unwrap_or_default()
                .iter()
                .filter_map(|term| match term {
                    Term::Playing(id) => Some(id.as_str()),
                    _ => None,
                }),
        )
    }
    pub fn otherwise(&self) -> &[Instruction] {
        self.0
            .branch
            .as_ref()
            .map_or(&[], |b| b.otherwise.as_slice())
    }
    /// Primary block, run unconditionally or when the condition is true.
    pub fn instructions(&self) -> impl Iterator<Item = (Op, &str)> + Clone {
        std::iter::once((self.0.op, self.0.target.as_str()))
            .chain(self.0.then.iter().map(|i| (i.op, i.target.as_str())))
    }
    fn validate_loops<'a>(
        &self,
        mut calls: impl Iterator<Item = (Op, &'a str)>,
        cells: u32,
    ) -> Result<(), String> {
        while let Some((op, target)) = calls.next() {
            let Op::Repeat { span, field, limit } = op else {
                continue;
            };
            let cursor = self
                .counters()
                .iter()
                .position(|c| c.name == target && !c.public)
                .ok_or("Expected a private loop cursor")?;
            if span == 0
                || if field {
                    usize::from(limit) >= self.counters().len()
                        || cells & (1 << limit) != 0
                        || usize::from(limit) == cursor
                } else {
                    limit > 32
                }
            {
                return Err("Invalid loop bounds".into());
            }
            for _ in 0..span {
                let (body, id) = calls.next().ok_or("Loop extends beyond its branch")?;
                let changes_cursor = match body {
                    Op::Repeat { .. } => return Err("Nested loops are unsupported".into()),
                    Op::ReadSlider(slot) => usize::from(slot) == cursor,
                    Op::Indexed(a) if a.write != 0 => a.write & (1 << cursor) != 0,
                    Op::Numeric(n) if n.write != 0 => false,
                    Op::Array(
                        ArrayOp::Reverse {
                            number: false,
                            mask,
                        }
                        | ArrayOp::FillInt { mask, .. },
                    ) => mask & (1 << cursor) != 0,
                    Op::Array(ArrayOp::Take { number: false, .. }) => id == target,
                    _ => id == target && (body.writes_counter() || matches!(body, Op::Numeric(_))),
                };
                if changes_cursor {
                    return Err("Loop cursor is read-only".into());
                }
            }
        }
        Ok(())
    }
    pub const TIMED_LIMIT: usize = 8;
    pub const FRAME_MS: u32 = 20;
    pub fn interval(&self) -> Option<u32> {
        (self.0.every_ms != 0).then_some(self.0.every_ms)
    }
    pub fn frame_label(&self) -> Option<&str> {
        self.0.frame_label.as_deref()
    }
    pub fn labeled(mut self, label: String) -> Result<Self, String> {
        self.0.frame_label = Some(label);
        self.0.try_into()
    }
    pub fn frame_time(&self) -> Option<u64> {
        (self.0.at_frame != 0).then_some(u64::from(self.0.at_frame) * u64::from(Self::FRAME_MS))
    }
    pub fn is_timed(&self) -> bool {
        self.interval().is_some() || self.frame_time().is_some()
    }
    pub fn on_frame(mut self, frame: u32) -> Result<Self, String> {
        if frame == 0 {
            return Err("Expected a positive scene frame".into());
        }
        self.0.at_frame = frame;
        self.0.try_into()
    }
    pub fn scheduled(mut self, ms: u32) -> Result<Self, String> {
        if ms == 0 {
            return Err("Expected a positive interval".into());
        }
        self.0.every_ms = ms;
        self.0.try_into()
    }
    pub fn is_collect(&self) -> bool {
        self.0.op == Op::Collect
    }
}
impl TryFrom<Object<EncodedProgram>> for Program {
    type Error = String;
    fn try_from(value: Object<EncodedProgram>) -> Result<Self, String> {
        value.0.try_into()
    }
}
impl TryFrom<EncodedProgram> for Program {
    type Error = String;
    fn try_from(value: EncodedProgram) -> Result<Self, String> {
        if let Some(branch) = &value.branch
            && (usize::from(branch.playing.is_some())
                + usize::from(branch.flag.is_some())
                + usize::from(branch.expression.is_some())
                != 1
                || branch.playing.as_deref() == Some("")
                || branch.guard != branch.otherwise.is_empty())
        {
            return Err(
                "Expected one condition and either a guard or a nonempty else block".into(),
            );
        }
        if value.then.len() + value.branch.as_ref().map_or(0, |b| b.otherwise.len()) >= Self::LIMIT
        {
            return Err("maximum 16 instructions per click".into());
        }
        let p = Self(value);
        if let Some(label) = p.frame_label()
            && (p.frame_time().is_none()
                || label.len() > 24
                || !label.starts_with(|c: char| c.is_ascii_alphabetic())
                || !label
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_'))
        {
            return Err("Expected a frame label of 1 to 24 ASCII letters, digits or underscores starting with a letter".into());
        }
        if p.frame_time().is_some()
            && (p.0.at_frame > 180000 || p.interval().is_some() || p.is_collect())
        {
            return Err(
                "Expected a single non-collection frame event at frame 1 through 180000".into(),
            );
        }
        if let Some(ms) = p.interval()
            && (ms > 60000 || !ms.is_multiple_of(Self::FRAME_MS) || p.is_collect())
        {
            return Err(
                "Expected a non-collection event at a multiple of 20 ms through 60000".into(),
            );
        }
        for op in p
            .instructions()
            .map(|(op, _)| op)
            .chain(p.otherwise().iter().map(|i| i.op))
        {
            if let Op::MoveBy { dx, dy } = op {
                Op::move_by(dx, dy)?;
            }
        }
        if p.flags().len() > Self::FLAG_LIMIT {
            return Err("Too many Boolean fields".into());
        }
        let mut names = std::collections::HashSet::new();
        for field in p.flags() {
            let name = &field.name;
            if !controller_identifier(name) || !names.insert(name.as_str()) {
                return Err("Invalid or duplicate Boolean field".into());
            }
        }
        if p.counters().len() > Self::COUNTER_LIMIT {
            return Err("Too many int fields".into());
        }
        let mut counters = std::collections::HashSet::new();
        for field in p.counters() {
            let id = field.name.as_str();
            if !controller_identifier(id) || names.contains(id) || !counters.insert(id) {
                return Err("Invalid or duplicate int field".into());
            }
        }
        if p.numbers().len() > Self::NUMBER_LIMIT {
            return Err("Too many Number fields".into());
        }
        let mut numbers = std::collections::HashSet::new();
        for field in p.numbers() {
            let id = field.name.as_str();
            if !controller_identifier(id)
                || names.contains(id)
                || counters.contains(id)
                || !numbers.insert(id)
                || !field.initial.value().is_finite()
            {
                return Err("Invalid or duplicate Number field".into());
            }
        }
        let mut texts = std::collections::HashSet::new();
        if p.texts().len() > TEXT_FIELDS
            || p.literals().len() > 256
            || p.literals().iter().any(|s| s.len() > TEXT_BYTES)
        {
            return Err("String storage limit exceeded".into());
        }
        for field in p.texts() {
            let id = field.name.as_str();
            if !controller_identifier(id)
                || names.contains(id)
                || numbers.contains(id)
                || counters.contains(id)
                || !texts.insert(id)
                || field.initial.len() > TEXT_BYTES
            {
                return Err("Invalid String field".into());
            }
        }
        let mut lengths = 0u32;
        let mut integers = 0u32;
        let mut decimals = 0u32;
        for bound in p.bounds() {
            let Some(length) = p.counters().get(usize::from(bound.length)) else {
                return Err("Invalid length slot".into());
            };
            let bit = 1u32 << bound.length;
            if length.public || length.initial != 0 || lengths & bit != 0 || bound.mask == 0 {
                return Err("Invalid array length".into());
            }
            lengths |= bit;
            if bound.number {
                if !number_mask(bound.mask, &p) || bound.mask & decimals != 0 {
                    return Err("Invalid Number array storage".into());
                }
                decimals |= bound.mask;
            } else {
                if bound.mask & !private_mask(p.counters()) != 0 || bound.mask & integers != 0 {
                    return Err("Invalid int array storage".into());
                }
                integers |= bound.mask;
            }
        }
        p.validate_loops(p.instructions(), integers)?;
        p.validate_loops(
            p.otherwise().iter().map(|i| (i.op, i.target.as_str())),
            integers,
        )?;
        if !p.valid_formulas(integers, decimals) {
            return Err("Invalid Number formula".into());
        }
        if lengths & integers != 0 {
            return Err("Length overlaps array storage".into());
        }
        for (op, target) in p
            .instructions()
            .chain(p.otherwise().iter().map(|i| (i.op, i.target.as_str())))
        {
            match op {
                Op::Text(write)
                    if !texts.contains(target)
                        || usize::from(write.slot)
                            >= if write.literal {
                                p.literals().len()
                            } else {
                                p.texts().len()
                            } =>
                {
                    return Err("Invalid String write".into());
                }
                Op::ReadInput(slot) if usize::from(slot) >= p.texts().len() => {
                    return Err("Invalid input destination".into());
                }
                Op::ReadSlider(slot) if usize::from(slot) >= p.counters().len() => {
                    return Err("Invalid slider destination".into());
                }
                Op::SetSlider(value) if value > 100 => return Err("Invalid slider value".into()),
                Op::Label(slot) if usize::from(slot) >= p.literals().len() => {
                    return Err("Invalid label literal".into());
                }
                Op::TextLength(slot) if usize::from(slot) >= p.texts().len() => {
                    return Err("Invalid String length".into());
                }
                _ => {}
            }
            if !p.bounds().is_empty() && !p.valid_access(op, target, lengths, integers, decimals) {
                return Err("Invalid access to bounded array storage".into());
            }
            if let Op::Shift { x, y } = op
                && (!x.valid(&p) || !y.valid(&p))
            {
                return Err("Invalid movement axis".into());
            }
            if let Op::Array(op) = op
                && !op.valid(&p, target)
            {
                return Err("Invalid array instruction".into());
            }
            if let Op::Transform { value: n, .. } | Op::Position { value: n, .. } | Op::Alpha(n) =
                op
                && (n.write != 0 || n.kind.converts() || !n.valid(&p))
            {
                return Err("Invalid display property assignment".into());
            }
            if let Op::ReadTransform { slot, .. }
            | Op::ReadPosition { slot, .. }
            | Op::ReadAlpha(slot) = op
                && usize::from(slot) >= p.numbers().len()
            {
                return Err("Invalid display property destination".into());
            }
            if let Op::Numeric(n) = op {
                let targets = if n.kind.converts() || n.write != 0 {
                    &counters
                } else {
                    &numbers
                };
                if !targets.contains(target) || !n.valid(&p) {
                    return Err("Invalid Number instruction".into());
                }
            }
        }
        if p.instructions()
            .chain(p.otherwise().iter().map(|i| (i.op, i.target.as_str())))
            .any(|(op, target)| {
                let missing_source = match op {
                    Op::Indexed(access) => !access.valid(p.counters()),
                    Op::CopyField(slot)
                    | Op::AddField(slot)
                    | Op::SubField(slot)
                    | Op::VisibleIf { slot, .. } => usize::from(slot) >= p.counters().len(),
                    _ => false,
                };
                missing_source || (op.writes_counter() && !counters.contains(target))
            })
        {
            return Err("Undeclared int field".into());
        }
        if let Some(terms) = p.expression() {
            if terms.len() > Self::TERM_LIMIT {
                return Err("Maximum 31 condition terms".into());
            }
            let readable = |name: &str| {
                p.counters()
                    .iter()
                    .position(|c| c.name == name)
                    .is_some_and(|s| integers & (1 << s) == 0)
            };
            let readable_number = |name: &str| {
                p.numbers()
                    .iter()
                    .position(|field| field.name == name)
                    .is_some_and(|s| decimals & (1 << s) == 0)
            };
            let mut needed = 1;
            for term in terms {
                if needed == 0 {
                    return Err("Trailing condition terms".into());
                }
                match term {
                    Term::And | Term::Or => needed += 1,
                    Term::Not => {}
                    Term::Number(left, _, rhs)
                        if readable_number(left)
                            && match rhs {
                                NumberOperand::Field(right) => readable_number(right),
                                NumberOperand::Constant(n) => n.value().is_finite(),
                            } =>
                    {
                        needed -= 1
                    }
                    Term::Equal(id, _) | Term::AtLeast(id, _) if readable(id) => needed -= 1,
                    Term::CountersEqual(a, b) | Term::CounterAtLeast(a, b)
                        if readable(a) && readable(b) =>
                    {
                        needed -= 1
                    }
                    Term::TextEqual(id, rhs)
                        if texts.contains(id.as_str()) && texts.contains(rhs.as_str()) =>
                    {
                        needed -= 1
                    }
                    Term::TextMatches(id, rhs)
                        if texts.contains(id.as_str()) && rhs.len() <= TEXT_BYTES =>
                    {
                        needed -= 1
                    }
                    Term::Flag(id) if names.contains(id.as_str()) => needed -= 1,
                    Term::Overlap(a, b) if controller_identifier(a) && controller_identifier(b) => {
                        needed -= 1
                    }
                    Term::Playing(id) | Term::Visible(id) | Term::Enabled(id)
                        if controller_identifier(id) =>
                    {
                        needed -= 1
                    }
                    _ => return Err("Invalid condition operand".into()),
                }
            }
            if needed != 0 {
                return Err("Incomplete Boolean expression".into());
            }
        }
        if p.flag_target().is_some_and(|name| !names.contains(name))
            || p.instructions()
                .chain(p.otherwise().iter().map(|i| (i.op, i.target.as_str())))
                .any(|(op, target)| op.writes_flag() && !names.contains(target))
        {
            return Err("Undeclared Boolean field".into());
        }
        if (!p.0.then.is_empty() || p.0.branch.is_some())
            && (p.instructions().any(|(op, _)| op == Op::Collect)
                || p.otherwise().iter().any(|i| i.op == Op::Collect))
        {
            return Err("collect must be the only instruction".into());
        }
        Ok(p)
    }
}
