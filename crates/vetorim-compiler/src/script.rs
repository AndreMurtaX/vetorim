//! Static scene controllers. No dependency on the scene format or runtime.
use std::{
    collections::{HashMap, HashSet},
    io::Read,
};
use vetorim_bytecode::{
    Binary64, Calculation, FORMULA_SLOT, Flag, Instruction, IntTest, NumberField, Numeric, Op,
    Predicate, Program, ScriptBindings, Step, Term,
};

fn transform_field(name: &str) -> Option<vetorim_bytecode::TransformField> {
    use vetorim_bytecode::TransformField::*;
    match name {
        "rotation" => Some(Rotation),
        "scaleX" => Some(ScaleX),
        "scaleY" => Some(ScaleY),
        _ => None,
    }
}
pub const MAX_BYTES: usize = 65536;

/// Source information for authoring tools only. Lines start at one. CRLF, CR and LF each count as one break.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandlerLocation {
    pub method: String,
    pub line: usize,
}

#[derive(Debug)]
pub struct LocatedController {
    pub bindings: ScriptBindings,
    pub handlers: HashMap<String, HandlerLocation>,
}

pub fn read_script(reader: impl Read) -> Result<String, String> {
    let mut source = String::new();
    reader
        .take(MAX_BYTES as u64 + 1)
        .read_to_string(&mut source)
        .map_err(|e| e.to_string())?;
    if source.len() > MAX_BYTES {
        return Err("Script exceeds 65536 bytes".into());
    }
    Ok(source)
}

struct Helper<'a> {
    parameters: Vec<&'a str>,
    result: Option<(bool, Op)>,
    instructions: Vec<Instruction>,
    used: bool,
    location: String,
}

enum TextOperand<'a> {
    Literal(String),
    Field(&'a str),
}
enum Constant {
    Text(String),
    Number(f64),
    Integer(i32),
    Boolean(bool),
}

enum IntOperand<'a> {
    Value(i32),
    Counter(&'a str),
}

enum Formula {
    Constant(f64),
    Live(Vec<Step>),
}
impl Formula {
    fn steps(self) -> Vec<Step> {
        match self {
            Self::Constant(n) => vec![Step::Literal {
                value: Binary64::encode(n),
            }],
            Self::Live(steps) => steps,
        }
    }
}
#[derive(Clone, Copy)]
enum Initial {
    Integer(i32),
    Number(Binary64),
}
type ClassFields<'a> = std::collections::BTreeMap<&'a str, Initial>;
#[derive(Clone, Copy)]
enum Update<'a> {
    Fixed(Op),
    Integer(&'a str, &'a str),
    Number(Calculation, &'a str),
}
type Methods<'a> = HashMap<&'a str, std::rc::Rc<[(&'a str, Update<'a>)]>>;
#[derive(Default, Clone)]
struct DataClass<'a> {
    fields: ClassFields<'a>,
    methods: Methods<'a>,
}

struct Parser<'a> {
    methods: HashMap<&'a str, Methods<'a>>,
    instances: HashMap<&'a str, HashMap<&'a str, &'a str>>,
    loop_index: Option<&'a str>,
    locals: HashMap<&'a str, &'a str>,
    local_slots: HashMap<usize, &'a str>,
    member_names: HashSet<&'a str>,
    texts: std::collections::BTreeMap<&'a str, String>,
    literals: Vec<String>,
    formulas: Vec<Vec<Step>>,
    cursors: std::collections::BTreeMap<i32, &'a str>,
    lengths: std::collections::BTreeMap<&'a str, &'a str>,
    fractional_arrays: HashSet<&'a str>,
    arrays: HashMap<&'a str, Vec<&'a str>>,
    numbers: std::collections::BTreeMap<&'a str, Binary64>,
    slots: &'a [String],
    constants: HashMap<&'a str, Constant>,
    text: &'a str,
    rest: &'a str,
    event: Option<(&'a str, &'a str)>,
    check_marks: std::collections::BTreeMap<String, String>,
    inputs: std::collections::BTreeMap<String, String>,
    sliders: std::collections::BTreeMap<String, String>,
    combo_boxes: std::collections::BTreeMap<String, (String, String)>,
    radio_anchors: std::collections::BTreeMap<String, String>,
    labels: Vec<String>,
    images: Vec<String>,
    sounds: Vec<String>,
    videos: Vec<String>,
    scene_groups: Vec<String>,
    buttons: std::collections::BTreeSet<&'a str>,
    counters: std::collections::BTreeMap<&'a str, i32>,
}

impl<'a> Parser<'a> {
    fn skip(&mut self) -> Result<(), String> {
        loop {
            self.rest = self
                .rest
                .trim_start_matches(|c: char| c.is_ascii_whitespace());
            if let Some(body) = self.rest.strip_prefix("/*") {
                let (_, rest) = body
                    .split_once("*/")
                    .ok_or_else(|| self.error("unterminated block comment"))?;
                self.rest = rest;
            } else if self.rest.starts_with("//") {
                self.rest = self.rest.trim_start_matches(|c| c != '\n' && c != '\r');
            } else {
                return Ok(());
            }
        }
    }
    fn line(&self) -> usize {
        // The editor treats CRLF, LF and lone CR as one line break each.
        let prefix = &self.text.as_bytes()[..self.text.len() - self.rest.len()];
        1 + prefix
            .iter()
            .enumerate()
            .filter(|&(i, &byte)| {
                byte == b'\n' || (byte == b'\r' && prefix.get(i + 1) != Some(&b'\n'))
            })
            .count()
    }
    fn error(&self, msg: impl std::fmt::Display) -> String {
        let prev = &self.text[..self.text.len() - self.rest.len()];
        let row = self.line();
        let col = prev.rsplit(['\r', '\n']).next().unwrap().chars().count() + 1;
        format!("{row}:{col}: {msg}")
    }
    fn token(&self) -> &'a str {
        if self.rest.starts_with('"') {
            let mut escaped = false;
            for (offset, c) in self.rest.char_indices().skip(1) {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    return &self.rest[..offset + 1];
                }
            }
            return self.rest;
        }
        if self.rest.starts_with("===") || self.rest.starts_with("!==") {
            return &self.rest[..3];
        }
        if [
            "&&", "||", "==", "!=", ">=", "<=", "++", "--", "+=", "-=", "*=", "/=",
        ]
        .iter()
        .any(|op| self.rest.starts_with(op))
        {
            return &self.rest[..2];
        }
        let n = self
            .rest
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        if n > 0 {
            &self.rest[..n]
        } else {
            &self.rest[..self.rest.chars().next().map_or(0, char::len_utf8)]
        }
    }
    fn expect(&mut self, expected: &str) -> Result<(), String> {
        if self.token() != expected {
            return Err(self.error(format!("expected '{expected}'")));
        }
        self.rest = &self.rest[expected.len()..];
        self.skip()
    }
    fn id(&mut self) -> Result<&'a str, String> {
        let id = self.token();
        if !vetorim_bytecode::controller_identifier(id) {
            return Err(self.error("expected an identifier"));
        }
        self.expect(id)?;
        Ok(id)
    }
    fn member(&mut self) -> Result<&'a str, String> {
        let mut mask = 0;
        let id = self.indexed_member(&mut mask, None)?;
        if mask != 0 {
            return Err(self.error("variable indices require an integer update"));
        }
        Ok(id)
    }
    // All listeners need identical tables before any operand is lowered to a slot.
    fn reserve_storage(&mut self) -> Result<(), String> {
        let saved = self.rest;
        let mut tokens = Vec::new();
        let mut offsets = Vec::new();
        while !self.rest.is_empty() {
            offsets.push(self.rest.len());
            let word = self.token();
            tokens.push(word);
            self.expect(word)?;
        }
        self.rest = saved;
        for pair in tokens.windows(2) {
            if pair[0] == "function" {
                self.member_names.insert(pair[1]);
            }
        }
        for (index, words) in tokens.windows(4).enumerate() {
            if words[2] != ":" {
                continue;
            }
            let offset = match words[0] {
                "var" => offsets[index],
                "(" | "," => offsets[index + 1],
                _ => continue,
            };
            let slot = match words.get(3).copied() {
                Some("int") => {
                    if self.counters.len() >= Program::COUNTER_LIMIT {
                        return Err(self.error("no free int slot for local"));
                    }
                    let slot = self.slots[self.counters.len()].as_str();
                    self.counters.insert(slot, 0);
                    slot
                }
                Some("Number") => {
                    if self.numbers.len() >= Program::NUMBER_LIMIT {
                        return Err(self.error("no free Number slot for local"));
                    }
                    let slot = self.slots[Program::COUNTER_LIMIT + self.numbers.len()].as_str();
                    self.numbers.insert(slot, Binary64::encode(0.0));
                    slot
                }
                _ => continue,
            };
            self.local_slots.insert(offset, slot);
        }
        for (offset, slice) in tokens.windows(3).enumerate() {
            let name = slice[0];
            if !self.lengths.contains_key(name) || slice[1] != "[" {
                continue;
            }
            let mut word = slice[2];
            if word == "this"
                && let Some(next) = tokens.get(offset + 4)
            {
                word = next;
            }
            let Some(index) = self.index_value(word) else {
                continue;
            };
            self.reserve_cursor(name, index)?;
        }
        Ok(())
    }
    fn index_value(&self, token: &str) -> Option<i32> {
        match self.constants.get(token) {
            Some(Constant::Integer(n)) => Some(*n),
            _ => token.parse().ok(),
        }
    }
    fn reserve_cursor(&mut self, name: &str, index: i32) -> Result<(), String> {
        if self.cursors.contains_key(&index) || self.arrays[name].get(index as usize).is_none() {
            return Ok(());
        }
        if self.counters.len() >= Program::COUNTER_LIMIT {
            return Err(self.error("no free int slot for bounded array index"));
        }
        let cursor = self.slots[self.counters.len()].as_str();
        self.counters.insert(cursor, index);
        self.cursors.insert(index, cursor);
        Ok(())
    }
    fn variable_name(&mut self) -> Result<&'a str, String> {
        let qualified = self.token() == "this";
        if qualified {
            self.expect("this")?;
            self.expect(".")?;
        }
        let name = self.id()?;
        if let Some(&slot) = self.locals.get(name) {
            if qualified {
                return Err(self.error("a local cannot be qualified with this"));
            }
            return Ok(slot);
        }
        if self.instances.contains_key(name) {
            self.expect(".")?;
            let field = self.id()?;
            return self.instances[name]
                .get(field)
                .copied()
                .ok_or_else(|| self.error(format!("unknown field {name}.{field}")));
        }
        Ok(name)
    }
    fn indexed_member(
        &mut self,
        mask: &mut u32,
        fractional: Option<&mut u32>,
    ) -> Result<&'a str, String> {
        if let Some((param, source)) = self.event
            && self.token() == param
        {
            self.expect(param)?;
            self.expect(".")?;
            self.expect("currentTarget")?;
            return Ok(source);
        }
        let id = self.variable_name()?;
        if self.token() != "[" {
            return Ok(id);
        }
        let at = self.error("array index");
        self.expect("[")?;
        // Parse a single index without recursively entering member().
        let index = if self
            .token()
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_digit)
        {
            self.decimal(false)?
        } else {
            let name = self.variable_name()?;
            if self.counters.contains_key(name) {
                self.expect("]")?;
                return self.masked_index(id, name, mask, fractional);
            }
            let Some(Constant::Integer(value)) = self.constants.get(name) else {
                return Err(format!("{at}: expected an int constant"));
            };
            *value
        };
        self.expect("]")?;
        let array = self
            .arrays
            .get(id)
            .ok_or_else(|| format!("{at}: {id} is not an Array"))?;
        let slot = array
            .get(index as usize)
            .copied()
            .ok_or_else(|| format!("{at}: {id}[{index}] outside length {}", array.len()))?;
        if self.lengths.contains_key(id) {
            let cursor = self
                .cursors
                .get(&index)
                .ok_or_else(|| format!("{at}: unavailable cursor"))?;
            return self.masked_index(id, cursor, mask, fractional);
        }
        Ok(slot)
    }
    fn masked_index(
        &self,
        id: &str,
        cursor: &'a str,
        mask: &mut u32,
        fractional: Option<&mut u32>,
    ) -> Result<&'a str, String> {
        if self.arrays.get(id).is_none_or(Vec::is_empty) {
            return Err(self.error("expected nonempty Array<int>"));
        }
        let bits = if self.fractional_arrays.contains(id) {
            fractional.ok_or_else(|| self.error("expected an int array"))?
        } else {
            mask
        };
        *bits = self.array_mask(id)?;
        Ok(cursor)
    }
    fn array_field(&mut self, name: &'a str) -> Result<(), String> {
        self.expect("Array")?;
        self.expect("<")?;
        let fractional = self.token() == "Number";
        self.expect(if fractional { "Number" } else { "int" })?;
        if self.token() == ">=" {
            self.expect(">=")?;
        } else {
            self.expect(">")?;
            self.expect("=")?;
        }
        if self.token() == "Array" {
            for part in ["Array", ".", "withCapacity", "("] {
                self.expect(part)?;
            }
            let capacity = self.constant_value()?;
            self.expect(")")?;
            self.expect(";")?;
            if !(1..=32).contains(&capacity) {
                return Err(self.error("array capacity must be 1 through 32"));
            }
            let n = capacity as usize;
            if self.counters.len() + 1 + if fractional { 0 } else { n } > Program::COUNTER_LIMIT
                || (fractional && self.numbers.len() + n > Program::NUMBER_LIMIT)
            {
                return Err(self.error("not enough slots for capacity and length"));
            }
            let length = self.slots[self.counters.len()].as_str();
            self.counters.insert(length, 0);
            self.lengths.insert(name, length);
            let mut elements = Vec::with_capacity(n);
            for _ in 0..n {
                let slot = if fractional {
                    let id = self.slots[Program::COUNTER_LIMIT + self.numbers.len()].as_str();
                    self.numbers.insert(id, Binary64::encode(0.0));
                    id
                } else {
                    let id = self.slots[self.counters.len()].as_str();
                    self.counters.insert(id, 0);
                    id
                };
                elements.push(slot);
            }
            if fractional {
                self.fractional_arrays.insert(name);
            }
            self.arrays.insert(name, elements);
            return Ok(());
        }
        self.expect("[")?;
        let mut elements = Vec::new();
        while self.token() != "]" {
            let slot = if fractional {
                if self.numbers.len() >= Program::NUMBER_LIMIT {
                    return Err(self.error("array elements and Number fields share 32 slots"));
                }
                let value = self.number_expression(0, 0, &mut 64)?;
                let slot = self.slots[Program::COUNTER_LIMIT + self.numbers.len()].as_str();
                self.numbers.insert(slot, Binary64::encode(value));
                slot
            } else {
                if self.counters.len() >= Program::COUNTER_LIMIT {
                    return Err(self.error("array elements and int fields share 32 slots"));
                }
                let value = self.constant_value()?;
                let slot = self.slots[self.counters.len()].as_str();
                self.counters.insert(slot, value);
                slot
            };
            elements.push(slot);
            if self.token() == "]" {
                break;
            }
            self.expect(",")?;
            if self.token() == "]" {
                return Err(self.error("expected an array element after ','"));
            }
        }
        self.expect("]")?;
        self.expect(";")?;
        if fractional {
            self.fractional_arrays.insert(name);
        }
        self.arrays.insert(name, elements);
        Ok(())
    }
    fn same_member(&mut self, target: &str) -> Result<(), String> {
        let at = self.error(format!("expected '{target}'"));
        if self.member()? != target {
            return Err(at);
        }
        Ok(())
    }
    fn boolean_literal(&mut self) -> Result<bool, String> {
        let token = self.token();
        if !matches!(token, "true" | "false") {
            return Err(self.error("expected true or false"));
        }
        self.expect(token)?;
        Ok(token == "true")
    }
    fn fixed_boolean(&mut self) -> Result<bool, String> {
        if matches!(self.token(), "true" | "false") {
            return self.boolean_literal();
        }
        let at = self.error("expected a Boolean literal or constant");
        let id = self.member()?;
        match self.constants.get(id) {
            Some(Constant::Boolean(value)) => Ok(*value),
            _ => Err(format!("{at}, found {id}")),
        }
    }
    fn slot_for(&self, source: &str) -> Result<u8, String> {
        // Program declarations use the same sorted map, limited to 32 entries.
        self.counters
            .keys()
            .position(|&name| name == source)
            .map(|index| index as u8)
            .ok_or_else(|| self.error(format!("expected an int field, found {source}")))
    }
    fn visibility_test(&mut self) -> Result<Op, String> {
        let id = self.member()?;
        if let Some(Constant::Boolean(value)) = self.constants.get(id) {
            return Ok(if *value { Op::Show } else { Op::Hide });
        }
        let slot = self.slot_for(id)?;
        let symbol = self.token();
        let test = match symbol {
            "==" | "===" => IntTest::Eq,
            "!=" | "!==" => IntTest::Ne,
            "<" => IntTest::Lt,
            "<=" => IntTest::Le,
            ">" => IntTest::Gt,
            ">=" => IntTest::Ge,
            _ => return Err(self.error("expected an int comparison for visibility")),
        };
        self.expect(symbol)?;
        let value = self.fixed_integer()?;
        Ok(Op::VisibleIf { slot, test, value })
    }
    fn operand(&mut self) -> Result<IntOperand<'a>, String> {
        let mut mask = 0;
        let value = self.indexed_operand(&mut mask)?;
        if mask != 0 {
            return Err(self.error("variable indices require an integer update"));
        }
        Ok(value)
    }
    fn indexed_operand(&mut self, mask: &mut u32) -> Result<IntOperand<'a>, String> {
        let negative = self.take_minus()?;
        if self.token() == "this" || vetorim_bytecode::controller_identifier(self.token()) {
            let math = self.token() == "Math";
            let at = self.error("int operand");
            let id = self.indexed_member(mask, None)?;
            if let Some(array) = self.arrays.get(id) {
                let length = array.len() as i32;
                self.expect(".")?;
                if self.token() == "capacity" {
                    self.expect("capacity")?;
                } else {
                    self.expect("length")?;
                    if let Some(&counter) = self.lengths.get(id) {
                        if negative {
                            return Err(self.error("cannot negate a live length"));
                        }
                        return Ok(IntOperand::Counter(counter));
                    }
                }
                return Ok(IntOperand::Value(if negative { -length } else { length }));
            }
            if math && id == "Math" && self.token() == "." {
                self.expect(".")?;
                let method = self.token();
                if !matches!(method, "round" | "floor" | "ceil") {
                    return Err(self.error("expected round, floor or ceil"));
                }
                self.expect(method)?;
                self.expect("(")?;
                let n = self.number_expression(0, 0, &mut 64)?;
                self.expect(")")?;
                let value = Calculation::try_from(method.to_owned())?
                    .to_int(n)
                    .ok_or_else(|| format!("{at}: Math.{method} exceeds int range"))?;
                return Ok(IntOperand::Value(if negative {
                    value
                        .checked_neg()
                        .ok_or_else(|| format!("{at}: negation exceeds int range"))?
                } else {
                    value
                }));
            }
            if let Some(Constant::Number(_)) = self.constants.get(id) {
                return Err(format!(
                    "{at}: convert Number with Math.round, Math.floor or Math.ceil"
                ));
            }
            if let Some(Constant::Integer(value)) = self.constants.get(id) {
                let n = if negative {
                    value
                        .checked_neg()
                        .ok_or_else(|| format!("{at}: negating {id} exceeds int range"))?
                } else {
                    *value
                };
                return Ok(IntOperand::Value(n));
            }
            if negative {
                return Err(format!(
                    "{at}: unary minus requires an int constant, found {id}"
                ));
            }
            if self.counters.contains_key(id) {
                return Ok(IntOperand::Counter(id));
            }
            return Err(format!(
                "{at}: expected an int field or constant, found {id}"
            ));
        }
        self.decimal(negative).map(IntOperand::Value)
    }
    fn movement_axis(&mut self) -> Result<vetorim_bytecode::Axis, String> {
        use vetorim_bytecode::Axis;
        if let Some(Op::Numeric(n)) = self.live_conversion()? {
            return Ok(Axis::Rounded {
                slot: n.slot,
                method: n.kind,
                mask: n.read,
            });
        }
        if self.token() == "this"
            || self.instances.contains_key(self.token())
            || self.locals.contains_key(self.token())
            || self.counters.contains_key(self.token())
            || self.arrays.contains_key(self.token())
        {
            let rest = self.rest;
            let mut mask = 0;
            let name = self.indexed_member(&mut mask, None)?;
            if self.counters.contains_key(name) {
                return Ok(Axis::Counter {
                    slot: self.slot_for(name)?,
                    mask,
                });
            }
            self.rest = rest;
        }
        let value = self.constant_value()?;
        if !(-10000..=10000).contains(&value) {
            return Err(self.error("moveBy expects two offsets from -10000 to 10000"));
        }
        Ok(Axis::Pixels { value })
    }
    fn number_slot(&mut self) -> Result<Option<(u8, u32)>, String> {
        if !self.numbers.is_empty()
            && (self.token() == "this"
                || self.instances.contains_key(self.token())
                || self.locals.contains_key(self.token())
                || self.numbers.contains_key(self.token())
                || self.arrays.contains_key(self.token()))
        {
            let saved = self.rest;
            let mut fractional = 0;
            let name = self.indexed_member(&mut 0, Some(&mut fractional))?;
            if fractional != 0 {
                return Ok(Some((self.slot_for(name)?, fractional)));
            }
            if let Some(slot) = self.numbers.keys().position(|&key| key == name) {
                return Ok(Some((slot as u8, 0)));
            }
            self.rest = saved;
        }
        Ok(None)
    }
    fn live_conversion(&mut self) -> Result<Option<Op>, String> {
        if self.numbers.is_empty()
            || self.token() != "Math"
            || self.arrays.contains_key("Math")
            || self.event.is_some_and(|(name, _)| name == "Math")
        {
            return Ok(None);
        }
        let saved = self.rest;
        self.expect("Math")?;
        if self.token() == "." {
            self.expect(".")?;
            let method = self.token();
            if matches!(method, "round" | "ceil" | "floor") {
                self.expect(method)?;
                self.expect("(")?;
                let value = self.number_rhs(Calculation::try_from(method.to_owned())?)?;
                if value.slot != u8::MAX {
                    self.expect(")")?;
                    return Ok(Some(Op::Numeric(value)));
                }
            }
        }
        self.rest = saved;
        Ok(None)
    }
    fn number_expression(&mut self, min: u8, depth: u8, remaining: &mut u8) -> Result<f64, String> {
        match self.formula(min, depth, remaining, false)? {
            Formula::Constant(n) => Ok(n),
            Formula::Live(_) => Err(self.error("expected a constant")),
        }
    }
    fn variable_or_event(&mut self) -> Result<&'a str, String> {
        if self.event.is_some_and(|(name, _)| name == self.token()) {
            self.member()
        } else {
            self.variable_name()
        }
    }
    fn number_operator(&mut self) -> Result<Calculation, String> {
        let symbol = self.token();
        let kind = match symbol {
            "=" => Calculation::Set,
            "+=" => Calculation::Add,
            "-=" => Calculation::Sub,
            "*=" => Calculation::Mul,
            "/=" => Calculation::Div,
            _ => return Err(self.error("expected =, +=, -=, *= or /= for Number")),
        };
        self.expect(symbol)?;
        Ok(kind)
    }
    fn number_rhs(&mut self, kind: Calculation) -> Result<Numeric, String> {
        match self.formula(0, 0, &mut 64, true)? {
            Formula::Constant(value) => {
                if kind == Calculation::Div && value == 0.0 {
                    return Err(self.error("division by zero"));
                }
                Ok(Numeric::constant(kind, value))
            }
            Formula::Live(steps) => {
                if steps.len() > Program::FORMULA_STEP_LIMIT {
                    return Err(self.error("maximum 255 compiled steps per Number formula"));
                }
                if let [Step::Field { slot, mask }] = steps.as_slice() {
                    return Ok(Numeric::field(kind, *slot, *mask));
                }
                let index = if let Some(index) = self.formulas.iter().position(|s| *s == steps) {
                    index
                } else {
                    if self.formulas.len() >= 64 {
                        return Err(self.error("maximum 64 live formulas"));
                    }
                    self.formulas.push(steps);
                    self.formulas.len() - 1
                };
                Ok(Numeric::field(kind, FORMULA_SLOT, index as u32))
            }
        }
    }
    fn math_call(
        &mut self,
        depth: u8,
        remaining: &mut u8,
        live: bool,
    ) -> Result<Option<Formula>, String> {
        if self.token() != "Math"
            || self.arrays.contains_key("Math")
            || self.event.is_some_and(|(name, _)| name == "Math")
        {
            return Ok(None);
        }
        let saved = self.rest;
        self.expect("Math")?;
        if self.token() != "." {
            self.rest = saved;
            return Ok(None);
        }
        self.expect(".")?;
        let method = self.token();
        if !matches!(method, "abs" | "min" | "max") {
            return Err(self.error("expected abs, min or max in Number expression"));
        }
        if depth >= 16 {
            return Err(self.error("maximum 16 nested Number groups"));
        }
        self.expect(method)?;
        self.expect("(")?;
        let left = self.formula(0, depth + 1, remaining, live)?;
        let result = if method == "abs" {
            match left {
                Formula::Constant(n) => Formula::Constant(n.abs()),
                Formula::Live(mut steps) => {
                    steps.push(Step::Abs {});
                    Formula::Live(steps)
                }
            }
        } else {
            self.expect(",")?;
            let right = self.formula(0, depth + 1, remaining, live)?;
            let maximum = method == "max";
            match (left, right) {
                (Formula::Constant(a), Formula::Constant(b)) => {
                    Formula::Constant(vetorim_bytecode::extremum(a, b, maximum))
                }
                (a, b) => {
                    let mut steps = a.steps();
                    steps.extend(b.steps());
                    steps.push(if maximum { Step::Max {} } else { Step::Min {} });
                    Formula::Live(steps)
                }
            }
        };
        self.expect(")")?;
        Ok(Some(result))
    }
    fn formula(
        &mut self,
        min: u8,
        depth: u8,
        remaining: &mut u8,
        live: bool,
    ) -> Result<Formula, String> {
        let negative = if self.token() == "+" {
            self.expect("+")?;
            false
        } else {
            self.take_minus()?
        };
        let mut value = if let Some(result) = self.math_call(depth, remaining, live)? {
            result
        } else if self.token() == "(" {
            if depth >= 16 {
                return Err(self.error("maximum 16 nested Number groups"));
            }
            self.expect("(")?;
            let inner = self.formula(0, depth + 1, remaining, live)?;
            self.expect(")")?;
            inner
        } else {
            if *remaining == 0 {
                return Err(self.error("maximum 64 Number operands"));
            }
            *remaining -= 1;
            if self
                .token()
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_digit)
            {
                let bytes = self.rest.as_bytes();
                let mut n = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
                if n > 1 && bytes[0] == b'0' {
                    return Err(self.error("leading zero in Number"));
                }
                if bytes.get(n) == Some(&b'.') {
                    n += 1;
                    let digits = bytes[n..].iter().take_while(|b| b.is_ascii_digit()).count();
                    if digits == 0 {
                        return Err(self.error("expected fractional digits"));
                    }
                    n += digits;
                }
                let number = self.rest[..n]
                    .parse::<f64>()
                    .map_err(|_| self.error("invalid Number"))?;
                if !number.is_finite() {
                    return Err(self.error("Number literal exceeds finite range"));
                }
                self.rest = &self.rest[n..];
                self.skip()?;
                Formula::Constant(number)
            } else if live && let Some((slot, mask)) = self.number_slot()? {
                Formula::Live(vec![Step::Field { slot, mask }])
            } else {
                let name = self.member()?;
                match self.constants.get(name) {
                    Some(Constant::Number(n)) => Formula::Constant(*n),
                    Some(Constant::Integer(n)) => Formula::Constant(f64::from(*n)),
                    _ => return Err(self.error(format!("expected numeric constant, found {name}"))),
                }
            }
        };
        if negative {
            match &mut value {
                Formula::Constant(n) => *n = -*n,
                Formula::Live(steps) => steps.push(Step::Neg {}),
            }
        }
        loop {
            let op = self.token();
            let precedence = match op {
                "+" | "-" => 1,
                "*" | "/" => 2,
                _ => break,
            };
            if precedence < min {
                break;
            }
            let at = self.error("Number expression");
            self.expect(op)?;
            let rhs = self.formula(precedence + 1, depth, remaining, live)?;
            if op == "/" && matches!(rhs,Formula::Constant(n) if n==0.0) {
                return Err(format!("{at}: division by zero"));
            }
            value = match (value, rhs) {
                (Formula::Constant(l), Formula::Constant(r)) => {
                    let result = match op {
                        "+" => l + r,
                        "-" => l - r,
                        "*" => l * r,
                        "/" => l / r,
                        _ => unreachable!(),
                    };
                    if !result.is_finite() {
                        return Err(format!("{at}: nonfinite result"));
                    }
                    Formula::Constant(result)
                }
                (l, r) => {
                    let mut steps = l.steps();
                    steps.extend(r.steps());
                    steps.push(match op {
                        "+" => Step::Add {},
                        "-" => Step::Sub {},
                        "*" => Step::Mul {},
                        "/" => Step::Div {},
                        _ => unreachable!(),
                    });
                    Formula::Live(steps)
                }
            };
        }
        Ok(value)
    }
    fn fixed_integer(&mut self) -> Result<i32, String> {
        match self.operand()? {
            IntOperand::Value(n) => Ok(n),
            IntOperand::Counter(id) => Err(self.error(format!("expected a constant, found {id}"))),
        }
    }
    fn take_minus(&mut self) -> Result<bool, String> {
        let negative = self.token() == "-";
        if negative {
            self.expect("-")?;
        }
        Ok(negative)
    }
    // Declarations and each movement axis have independent operand budgets.
    fn constant_value(&mut self) -> Result<i32, String> {
        self.constant_expression(0, 0, &mut 64)
    }
    fn constant_expression(
        &mut self,
        min: u8,
        depth: u8,
        remaining: &mut u8,
    ) -> Result<i32, String> {
        let mut value = if self.token() == "(" {
            if depth >= 16 {
                return Err(self.error("maximum 16 nested constant groups"));
            }
            self.expect("(")?;
            let result = self.constant_expression(0, depth + 1, remaining)?;
            self.expect(")")?;
            result
        } else {
            if *remaining == 0 {
                return Err(self.error("maximum 64 constant operands"));
            }
            *remaining -= 1;
            self.fixed_integer()?
        };
        loop {
            let op = self.token();
            let precedence = match op {
                "+" | "-" => 1,
                "*" => 2,
                _ => break,
            };
            if precedence < min {
                break;
            }
            let position = self.rest;
            self.expect(op)?;
            let rhs = self.constant_expression(precedence + 1, depth, remaining)?;
            value = match op {
                "+" => value.checked_add(rhs),
                "-" => value.checked_sub(rhs),
                "*" => value.checked_mul(rhs),
                _ => unreachable!(),
            }
            .ok_or_else(|| {
                self.rest = position;
                self.error(format!("int constant overflow at '{op}'"))
            })?;
        }
        Ok(value)
    }
    fn decimal(&mut self, negative: bool) -> Result<i32, String> {
        let digits = self.token();
        if digits.is_empty()
            || !digits.bytes().all(|b| b.is_ascii_digit())
            || (digits.len() > 1 && digits.starts_with('0'))
        {
            return Err(self.error("expected decimal int literal"));
        }
        let number = digits
            .parse::<i64>()
            .ok()
            .and_then(|n| i32::try_from(if negative { -n } else { n }).ok())
            .ok_or_else(|| self.error("int literal out of range"))?;
        self.expect(digits)?;
        Ok(number)
    }
    // Precedence climbing. Depth counts only explicit parentheses and unary !.
    fn predicate(
        &mut self,
        fields: &HashMap<&str, bool>,
        flags: &HashMap<&str, bool>,
        min: u8,
        depth: u8,
    ) -> Result<Vec<Term>, String> {
        if depth > 12 {
            return Err(self.error("maximum condition nesting is 12"));
        }
        let mut typed_comparison = false;
        let mut terms = match self.token() {
            "(" => {
                self.expect("(")?;
                let inner = self.predicate(fields, flags, 0, depth + 1)?;
                self.expect(")")?;
                inner
            }
            "!" => {
                self.expect("!")?;
                let mut inner = self.predicate(fields, flags, 4, depth + 1)?;
                inner.insert(0, Term::Not);
                inner
            }
            _ => {
                let pos = self.error("condition");
                let mut id = self.member()?;
                if let Some(&length) = self.lengths.get(id) {
                    self.expect(".")?;
                    self.expect("length")?;
                    id = length;
                }
                if self.texts.contains_key(id) {
                    typed_comparison = true;
                    let op = self.token();
                    if min == 4 || !matches!(op, "==" | "===" | "!=" | "!==") {
                        return Err(self.error("expected String equality"));
                    }
                    self.expect(op)?;
                    let term = match self.text_operand()? {
                        TextOperand::Literal(value) => Term::TextMatches(id.into(), value),
                        TextOperand::Field(name) => Term::TextEqual(id.into(), name.into()),
                    };
                    if op.starts_with('!') {
                        vec![Term::Not, term]
                    } else {
                        vec![term]
                    }
                } else if self.numbers.contains_key(id) {
                    use vetorim_bytecode::NumberOperand;
                    typed_comparison = true;
                    if min == 4 {
                        return Err(self.error("negate a parenthesized comparison"));
                    }
                    let symbol = self.token();
                    let test = match symbol {
                        "==" | "===" => IntTest::Eq,
                        "!=" | "!==" => IntTest::Ne,
                        "<" => IntTest::Lt,
                        "<=" => IntTest::Le,
                        ">" => IntTest::Gt,
                        ">=" => IntTest::Ge,
                        _ => return Err(self.error("expected a Number comparison")),
                    };
                    self.expect(symbol)?;
                    let rhs = if let Some((slot, mask)) = self.number_slot()? {
                        if mask != 0 {
                            return Err(
                                self.error("copy indexed Number to a scalar before comparison")
                            );
                        }
                        NumberOperand::Field(
                            self.numbers
                                .keys()
                                .nth(usize::from(slot))
                                .ok_or_else(|| self.error("unknown Number"))?
                                .to_string(),
                        )
                    } else {
                        NumberOperand::Constant(Binary64::encode(
                            self.number_expression(0, 0, &mut 64)?,
                        ))
                    };
                    vec![Term::Number(id.into(), test, rhs)]
                } else if self.counters.contains_key(id) {
                    typed_comparison = true;
                    if min == 4 {
                        return Err(self.error("negate a parenthesized comparison"));
                    }
                    let op = self.token();
                    if !matches!(op, "==" | "===" | "!=" | "!==" | "<" | "<=" | ">" | ">=") {
                        return Err(self.error("expected an int comparison"));
                    }
                    self.expect(op)?;
                    let (term, negate) = match self.operand()? {
                        IntOperand::Counter(rhs) => match op {
                            "==" | "===" | "!=" | "!==" => (
                                Term::CountersEqual(id.into(), rhs.into()),
                                op.starts_with('!'),
                            ),
                            "<" | ">=" => (Term::CounterAtLeast(id.into(), rhs.into()), op == "<"),
                            _ => (Term::CounterAtLeast(rhs.into(), id.into()), op == ">"),
                        },
                        IntOperand::Value(n) => {
                            // AtLeast(MIN) is true for every int.
                            match op {
                                "==" | "===" | "!=" | "!==" => {
                                    (Term::Equal(id.into(), n), op.starts_with('!'))
                                }
                                "<" | ">=" => (Term::AtLeast(id.into(), n), op == "<"),
                                _ => match n.checked_add(1) {
                                    Some(next) => (Term::AtLeast(id.into(), next), op == "<="),
                                    None => (Term::AtLeast(id.into(), i32::MIN), op == ">"),
                                },
                            }
                        }
                    };
                    if negate {
                        vec![Term::Not, term]
                    } else {
                        vec![term]
                    }
                } else if flags.contains_key(id) {
                    vec![Term::Flag(id.into())]
                } else {
                    let Some(&clip) = fields.get(id) else {
                        return Err(format!("{pos}: unknown field {id}"));
                    };
                    self.expect(".")?;
                    if self.token() == "hitTestObject" {
                        self.expect("hitTestObject")?;
                        self.expect("(")?;
                        let other = self.member()?;
                        if !fields.contains_key(other) {
                            return Err(format!("{pos}: expected a scene field, found {other}"));
                        }
                        self.expect(")")?;
                        vec![Term::Overlap(id.into(), other.into())]
                    } else if self.token() == "expanded" {
                        self.expect("expanded")?;
                        let (list, _) = self
                            .combo_boxes
                            .get(id)
                            .ok_or_else(|| self.error("expanded requires a ComboBox"))?;
                        vec![Term::Visible(list.clone())]
                    } else if self.token() == "selected" {
                        self.expect("selected")?;
                        if !self.radio_anchors.contains_key(id) {
                            return Err(self.error("selected requires a RadioButton"));
                        }
                        vec![Term::Visible(self.check_marks[id].clone())]
                    } else if self.token() == "checked" {
                        if self.radio_anchors.contains_key(id) {
                            return Err(self.error("use selected on a RadioButton"));
                        }
                        self.expect("checked")?;
                        let mark = self
                            .check_marks
                            .get(id)
                            .ok_or_else(|| self.error("checked requires a CheckBox"))?;
                        vec![Term::Visible(mark.clone())]
                    } else if self.token() == "enabled" {
                        if !self.buttons.contains(id) {
                            return Err(format!("{pos}: {id} requires Button"));
                        }
                        self.expect("enabled")?;
                        vec![Term::Enabled(id.into())]
                    } else if self.token() == "visible" {
                        self.expect("visible")?;
                        vec![Term::Visible(id.into())]
                    } else {
                        if !clip {
                            return Err(format!("{pos}: {id} requires MovieClip"));
                        }
                        self.expect("playing")?;
                        vec![Term::Playing(id.into())]
                    }
                }
            }
        };
        // Unary ! binds first. Equality binds more tightly than && and ||.
        // Consume only one comparison at this level, including numeric comparisons.
        if min <= 3 && !typed_comparison && matches!(self.token(), "==" | "===" | "!=" | "!==") {
            let op = self.token();
            self.expect(op)?;
            let value = self.fixed_boolean()?;
            if value == op.starts_with('!') {
                if terms.len() >= Program::TERM_LIMIT {
                    return Err(self.error("maximum 31 condition terms"));
                }
                terms.insert(0, Term::Not);
            }
        }
        loop {
            let (precedence, operator) = match self.token() {
                "&&" => (2, Term::And),
                "||" => (1, Term::Or),
                _ => break,
            };
            if precedence < min {
                break;
            }
            self.expect(self.token())?;
            let rhs = self.predicate(fields, flags, precedence + 1, depth)?;
            if terms.len() + rhs.len() + 1 > Program::TERM_LIMIT {
                return Err(self.error("maximum 31 condition terms"));
            }
            terms.insert(0, operator);
            terms.extend(rhs);
        }
        Ok(terms)
    }
    // A normal if leaves its primary block open. Early returns instead guard
    // the remaining statements with !(first || second || ...).
    fn handler_prefix(
        &mut self,
        fields: &HashMap<&str, bool>,
        flags: &HashMap<&str, bool>,
    ) -> Result<(Option<Predicate>, bool), String> {
        let mut exits = Vec::new();
        while self.token() == "if" {
            self.expect("if")?;
            self.expect("(")?;
            let terms = self.predicate(fields, flags, 0, 0)?;
            self.expect(")")?;
            self.expect("{")?;
            if self.token() != "return" {
                if !exits.is_empty() {
                    return Err(self.error("expected return guard or ordinary statements"));
                }
                let predicate = match terms.as_slice() {
                    [Term::Flag(id)] => Predicate::Flag(id.clone()),
                    [Term::Playing(id)] => Predicate::Playing(id.clone()),
                    _ => Predicate::Expression(terms),
                };
                return Ok((Some(predicate), true));
            }
            self.expect("return")?;
            self.expect(";")?;
            self.expect("}")?;
            if !exits.is_empty() {
                exits.insert(0, Term::Or);
            }
            if exits.len() + terms.len() + 1 > Program::TERM_LIMIT {
                return Err(self.error("maximum 31 condition terms including return guards"));
            }
            exits.extend(terms);
        }
        if exits.is_empty() {
            return Ok((None, false));
        }
        exits.insert(0, Term::Not);
        Ok((Some(Predicate::Expression(exits)), false))
    }

    fn array_mask(&self, name: &str) -> Result<u32, String> {
        let elements = &self.arrays[name];
        let number = self.fractional_arrays.contains(name);
        let mut mask = 0;
        for element in elements {
            let slot = if number {
                self.numbers
                    .keys()
                    .position(|id| id == element)
                    .ok_or_else(|| self.error("unknown Number element"))?
            } else {
                usize::from(self.slot_for(element)?)
            };
            mask |= 1u32 << slot;
        }
        Ok(mask)
    }
    fn array_method(&mut self, name: &str) -> Result<Instruction, String> {
        use vetorim_bytecode::ArrayOp;
        let number = self.fractional_arrays.contains(name);
        let elements = &self.arrays[name];
        let target = elements.first().copied().unwrap_or(name).to_owned();
        let mask = self.array_mask(name)?;
        self.expect(".")?;
        let method = self.token();
        let push = method == "push";
        if !matches!(method, "reverse" | "fill")
            && !(self.lengths.contains_key(name) && matches!(method, "push" | "pop" | "clear"))
        {
            return Err(self.error("expected reverse or fill"));
        }
        self.expect(method)?;
        self.expect("(")?;
        let action = if matches!(method, "pop" | "clear") {
            ArrayOp::Shrink {
                mask,
                number,
                clear: method == "clear",
            }
        } else if method == "reverse" {
            ArrayOp::Reverse { mask, number }
        } else if number {
            let n = self.number_rhs(Calculation::Set)?;
            ArrayOp::FillNumber {
                push,
                mask,
                slot: n.slot,
                literal: n.literal,
                read: n.read,
            }
        } else {
            let mut read = 0;
            let (field, operand) = match self.indexed_operand(&mut read)? {
                IntOperand::Counter(id) => (true, i32::from(self.slot_for(id)?)),
                IntOperand::Value(n) => (false, n),
            };
            ArrayOp::FillInt {
                push,
                mask,
                field,
                operand,
                read,
            }
        };
        self.expect(")")?;
        self.expect(";")?;
        Ok(Instruction {
            target,
            op: Op::Array(if mask == 0 { ArrayOp::Empty {} } else { action }),
        })
    }
    fn text_operand(&mut self) -> Result<TextOperand<'a>, String> {
        let token = self.token();
        if !token.starts_with('"') {
            let name = self.member()?;
            if self.texts.contains_key(name) {
                return Ok(TextOperand::Field(name));
            }
            if let Some(Constant::Text(value)) = self.constants.get(name) {
                return Ok(TextOperand::Literal(value.clone()));
            }
            return Err(self.error("expected a String field, constant or literal"));
        }
        let inner = token[1..]
            .strip_suffix('"')
            .ok_or_else(|| self.error("unterminated String"))?;
        let mut chars = inner.chars();
        let mut value = String::new();
        while let Some(c) = chars.next() {
            let c = match c {
                '\\' => match chars.next() {
                    Some('n') => '\n',
                    Some('t') => '\t',
                    Some('r') => '\r',
                    Some('"') => '"',
                    Some('\\') => '\\',
                    _ => return Err(self.error("invalid String escape")),
                },
                c if c.is_control() => return Err(self.error("unescaped control in String")),
                c => c,
            };
            value.push(c);
        }
        if value.len() > vetorim_bytecode::TEXT_BYTES {
            return Err(self.error("String exceeds 1024 bytes"));
        }
        self.expect(token)?;
        Ok(TextOperand::Literal(value))
    }
    fn text_slot(&self, name: &str) -> Result<u8, String> {
        self.texts
            .keys()
            .position(|&id| id == name)
            .and_then(|n| u8::try_from(n).ok())
            .ok_or_else(|| self.error("unknown String slot"))
    }
    fn literal_slot(&mut self, value: String) -> Result<u8, String> {
        let slot = if let Some(index) = self.literals.iter().position(|v| *v == value) {
            index
        } else {
            if self.literals.len() >= 256 {
                return Err(self.error("maximum 256 String literals per program"));
            }
            self.literals.push(value);
            self.literals.len() - 1
        };
        Ok(slot as u8)
    }
    fn text_write(&mut self) -> Result<Op, String> {
        let append = self.token() == "+=";
        self.expect(if append { "+=" } else { "=" })?;
        let (literal, slot) = match self.text_operand()? {
            TextOperand::Field(name) => (false, self.text_slot(name)?),
            TextOperand::Literal(value) => (true, self.literal_slot(value)?),
        };
        self.expect(";")?;
        Ok(Op::Text(vetorim_bytecode::TextWrite {
            slot,
            literal,
            append,
        }))
    }
    fn text_length(&mut self) -> Result<Option<Op>, String> {
        if self.texts.is_empty() {
            return Ok(None);
        }
        let saved = self.rest;
        self.expect("=")?;
        if self.token() == "this" {
            self.expect("this")?;
            self.expect(".")?;
        }
        let name = self.token();
        if !self.texts.contains_key(name) {
            self.rest = saved;
            return Ok(None);
        }
        self.expect(name)?;
        self.expect(".")?;
        self.expect("length")?;
        self.expect(";")?;
        Ok(Some(Op::TextLength(self.text_slot(name)?)))
    }
    fn pop_assignment(&mut self, target: &str) -> Result<Option<Instruction>, String> {
        let saved = self.rest;
        self.expect("=")?;
        if self.token() == "this" {
            self.expect("this")?;
            self.expect(".")?;
        }
        let name = self.token();
        if self.lengths.contains_key(name) {
            self.expect(name)?;
            if self.token() == "." {
                self.expect(".")?;
                if self.token() == "pop" {
                    self.expect("pop")?;
                    self.expect("(")?;
                    self.expect(")")?;
                    self.expect(";")?;
                    let number = self.fractional_arrays.contains(name);
                    if (if number {
                        !self.numbers.contains_key(target)
                    } else {
                        !self.counters.contains_key(target)
                    }) || self.arrays.values().any(|items| items.contains(&target))
                    {
                        return Err(
                            self.error("pop requires a scalar destination of the element type")
                        );
                    }
                    let mask = self.array_mask(name)?;
                    return Ok(Some(Instruction {
                        target: target.into(),
                        op: Op::Array(vetorim_bytecode::ArrayOp::Take { mask, number }),
                    }));
                }
            }
        }
        self.rest = saved;
        Ok(None)
    }
    fn value_op(&mut self, number: bool) -> Result<Op, String> {
        if number {
            return Ok(Op::Numeric(self.number_rhs(Calculation::Set)?));
        }
        if let Some(op) = self.live_conversion()? {
            return Ok(op);
        }
        let mut read = 0;
        Ok(match self.indexed_operand(&mut read)? {
            IntOperand::Value(value) => Op::SetInt(value),
            IntOperand::Counter(name) if read == 0 => Op::CopyField(self.slot_for(name)?),
            IntOperand::Counter(name) => Op::Indexed(vetorim_bytecode::Indexed {
                write: 0,
                read,
                field: true,
                operand: i32::from(self.slot_for(name)?),
                add: false,
                subtract: false,
            }),
        })
    }
    fn expand(
        &mut self,
        helper: &mut Helper<'a>,
        instructions: &mut Vec<Instruction>,
        destination: Option<&str>,
    ) -> Result<(), String> {
        if self.event.is_none() {
            return Err(self.error("helpers cannot call other methods"));
        }
        let output = match (helper.result, destination) {
            (None, None) => None,
            (Some((number, op)), Some(target))
                if (if number {
                    self.numbers.contains_key(target)
                } else {
                    self.counters.contains_key(target)
                }) && !self.arrays.values().any(|items| items.contains(&target)) =>
            {
                Some(Instruction {
                    op,
                    target: target.into(),
                })
            }
            _ => return Err(self.error(
                "expected matching scalar destination for a value function or standalone void call",
            )),
        };
        if instructions.len()
            + 2 * helper.parameters.len()
            + helper.instructions.len()
            + usize::from(output.is_some())
            > Program::LIMIT
        {
            return Err(self.error("maximum 16 instructions after expanding helper"));
        }
        self.expect("(")?;
        for (index, &slot) in helper.parameters.iter().enumerate() {
            if index != 0 {
                self.expect(",")?;
            }
            let number = self.numbers.contains_key(slot);
            let op = if number {
                Op::Numeric(Numeric::constant(Calculation::Set, 0.0))
            } else {
                Op::Zero
            };
            instructions.push(Instruction {
                op,
                target: slot.into(),
            });
            instructions.push(Instruction {
                op: self.value_op(number)?,
                target: slot.into(),
            });
        }
        self.expect(")")?;
        self.expect(";")?;
        instructions.extend_from_slice(&helper.instructions);
        instructions.extend(output);
        helper.used = true;
        Ok(())
    }
    fn loop_start(&mut self) -> Result<bool, String> {
        if self.token() != "for" {
            return Ok(false);
        }
        let saved = self.rest;
        self.expect("for")?;
        if self.token() == "(" {
            self.expect("(")?;
            if self.token() == "var" {
                return Ok(true);
            }
        }
        self.rest = saved;
        Ok(false)
    }
    fn loop_header(&mut self) -> Result<(&'a str, &'a str, bool, u8), String> {
        if self.loop_index.is_some() {
            return Err(self.error("nested loops are unsupported"));
        }
        let offset = self.rest.len();
        self.expect("var")?;
        let name = self.id()?;
        if self.member_names.contains(name)
            || self.locals.contains_key(name)
            || self.event.is_some_and(|(param, _)| param == name)
            || name == "Math"
        {
            return Err(self.error("duplicate or shadowed loop cursor"));
        }
        self.expect(":")?;
        self.expect("int")?;
        self.expect("=")?;
        self.expect("0")?;
        self.expect(";")?;
        self.expect(name)?;
        self.expect("<")?;
        let (field, limit) = match self.operand()? {
            IntOperand::Counter(id) => (true, self.slot_for(id)?),
            IntOperand::Value(n) if (0..=32).contains(&n) => (false, n as u8),
            _ => return Err(self.error("loop limit must be 0 through 32")),
        };
        self.expect(";")?;
        self.expect(name)?;
        self.expect("++")?;
        self.expect(")")?;
        self.expect("{")?;
        let slot = *self
            .local_slots
            .get(&offset)
            .ok_or_else(|| self.error("missing loop storage"))?;
        Ok((name, slot, field, limit))
    }
    fn calls(
        &mut self,
        fields: &HashMap<&str, bool>,
        flags: &HashMap<&str, bool>,
        helpers: &mut std::collections::BTreeMap<&'a str, Helper<'a>>,
    ) -> Result<Vec<Instruction>, String> {
        let mut instructions = Vec::new();
        let mut pending = None;
        while self.token() != "}" {
            // A name becomes visible only after its own initializer.
            if let Some((name, slot)) = pending.take() {
                self.locals.insert(name, slot);
            }
            if instructions.len() >= Program::LIMIT {
                return Err(self.error("maximum 16 calls per handler"));
            }
            if self.loop_start()? {
                let (name, slot, field, limit) = self.loop_header()?;
                let outside = self.locals.clone();
                self.loop_index = Some(slot);
                self.locals.insert(name, slot);
                let body = self.calls(fields, flags, helpers)?;
                self.locals = outside;
                self.loop_index = None;
                if body.is_empty() || instructions.len() + 1 + body.len() > Program::LIMIT {
                    return Err(self.error("expected nonempty loop within 16 instructions"));
                }
                let span = body.len() as u8;
                instructions.push(Instruction {
                    op: Op::Repeat { span, field, limit },
                    target: slot.into(),
                });
                instructions.extend(body);
                continue;
            }
            if self.instance_call(&mut instructions)? {
                continue;
            }
            let pos = self.error("call");
            let mut write = 0;
            let mut fractional = 0;
            let target = if self.token() == "var" {
                let offset = self.rest.len();
                self.expect("var")?;
                let name = self.id()?;
                if self.member_names.contains(name)
                    || self.locals.contains_key(name)
                    || self.event.is_some_and(|(param, _)| name == param)
                    || name == "Math"
                {
                    return Err(format!("{pos}: duplicate or shadowed local {name}"));
                }
                self.expect(":")?;
                let kind = self.token();
                if !matches!(kind, "int" | "Number") {
                    return Err(self.error("expected int or Number local"));
                }
                self.expect(kind)?;
                if self.token() != "=" {
                    return Err(self.error("expected local initializer"));
                }
                let slot = *self
                    .local_slots
                    .get(&offset)
                    .ok_or_else(|| self.error("missing local storage"))?;
                if instructions.len() + 2 > Program::LIMIT {
                    return Err(self.error("maximum 16 instructions after local initialization"));
                }
                // An invalid runtime read skips its assignment. Clear any previous invocation first.
                let op = if kind == "int" {
                    Op::Zero
                } else {
                    Op::Numeric(Numeric::constant(Calculation::Set, 0.0))
                };
                instructions.push(Instruction {
                    op,
                    target: slot.into(),
                });
                pending = Some((name, slot));
                slot
            } else {
                self.indexed_member(&mut write, Some(&mut fractional))?
            };
            if self.loop_index == Some(target) && write == 0 && fractional == 0 {
                return Err(self.error("loop cursor is read-only"));
            }
            if self.token() == "(" {
                let helper = helpers.get_mut(target).ok_or_else(|| {
                    format!("{pos}: expected a previously declared helper, found {target}")
                })?;
                self.expand(helper, &mut instructions, None)?;
                continue;
            }
            if self.token() == "=" && !helpers.is_empty() && write == 0 && fractional == 0 {
                let saved = self.rest;
                self.expect("=")?;
                if self.token() == "this" {
                    self.expect("this")?;
                    self.expect(".")?;
                }
                let method = self.token();
                if let Some(helper) = helpers.get_mut(method) {
                    self.expect(method)?;
                    if self.token() == "(" {
                        self.expand(helper, &mut instructions, Some(target))?;
                        continue;
                    }
                }
                self.rest = saved;
            }
            if self.arrays.contains_key(target) {
                instructions.push(self.array_method(target)?);
                continue;
            }
            if self.texts.contains_key(target) {
                if self.token() == "=" && !self.inputs.is_empty() {
                    let saved = self.rest;
                    self.expect("=")?;
                    if let Ok(id) = self.variable_or_event()
                        && self.inputs.contains_key(id)
                    {
                        self.expect(".")?;
                        self.expect("text")?;
                        self.expect(";")?;
                        instructions.push(Instruction {
                            op: Op::ReadInput(self.text_slot(target)?),
                            target: id.into(),
                        });
                        continue;
                    }
                    self.rest = saved;
                }
                instructions.push(Instruction {
                    target: target.into(),
                    op: self.text_write()?,
                });
                continue;
            }
            if self.token() == "="
                && write == 0
                && fractional == 0
                && self.counters.contains_key(target)
                && let Some(op) = self.text_length()?
            {
                instructions.push(Instruction {
                    target: target.into(),
                    op,
                });
                continue;
            }
            if self.constants.contains_key(target) {
                return Err(format!("{pos}: cannot modify constant {target}"));
            }
            if self.token() == "="
                && write == 0
                && fractional == 0
                && !self.lengths.is_empty()
                && let Some(op) = self.pop_assignment(target)?
            {
                instructions.push(op);
                continue;
            }
            if self.token() == "="
                && fractional == 0
                && self.numbers.contains_key(target)
                && !self.arrays.values().any(|items| items.contains(&target))
            {
                let saved = self.rest;
                self.expect("=")?;
                if let Ok(object) = self.variable_or_event()
                    && fields.contains_key(object)
                    && self.token() == "."
                {
                    self.expect(".")?;
                    let axis = self.token();
                    if matches!(axis, "x" | "y" | "alpha") || transform_field(axis).is_some() {
                        self.expect(axis)?;
                        self.expect(";")?;
                        let slot = self.numbers.keys().position(|id| *id == target).unwrap() as u8;
                        instructions.push(Instruction {
                            op: if let Some(field) = transform_field(axis) {
                                Op::ReadTransform { field, slot }
                            } else if axis == "alpha" {
                                Op::ReadAlpha(slot)
                            } else {
                                Op::ReadPosition {
                                    y: axis == "y",
                                    slot,
                                }
                            },
                            target: object.into(),
                        });
                        continue;
                    }
                }
                self.rest = saved;
            }
            if fractional != 0 || self.numbers.contains_key(target) {
                let kind = self.number_operator()?;
                let mut n = self.number_rhs(kind)?;
                n.write = fractional;
                self.expect(";")?;
                instructions.push(Instruction {
                    op: Op::Numeric(n),
                    target: target.into(),
                });
                continue;
            }
            if self.counters.contains_key(target) {
                let symbol = self.token();
                if !matches!(symbol, "++" | "--" | "=" | "+=" | "-=") {
                    return Err(self.error("expected ++, --, =, += or -= for int"));
                }
                self.expect(symbol)?;
                if write == 0 && symbol == "=" && !self.sliders.is_empty() {
                    let saved = self.rest;
                    if let Ok(object) = self.variable_or_event()
                        && self.sliders.contains_key(object)
                        && self.token() == "."
                    {
                        self.expect(".")?;
                        self.expect("value")?;
                        self.expect(";")?;
                        instructions.push(Instruction {
                            op: Op::ReadSlider(self.slot_for(target)?),
                            target: object.into(),
                        });
                        continue;
                    }
                    self.rest = saved;
                }
                if write == 0
                    && symbol == "="
                    && let Some(op) = self.live_conversion()?
                {
                    self.expect(";")?;
                    instructions.push(Instruction {
                        op,
                        target: target.into(),
                    });
                    continue;
                }
                let mut read = 0;
                let rhs = match symbol {
                    "++" | "--" => IntOperand::Value(1),
                    _ => self.indexed_operand(&mut read)?,
                };
                let add = matches!(symbol, "++" | "+=");
                let subtract = matches!(symbol, "--" | "-=");
                let op = if write != 0 || read != 0 {
                    let (field, operand) = match rhs {
                        IntOperand::Value(n) => (false, n),
                        IntOperand::Counter(name) => (true, i32::from(self.slot_for(name)?)),
                    };
                    Op::Indexed(vetorim_bytecode::Indexed {
                        write,
                        read,
                        field,
                        operand,
                        add,
                        subtract,
                    })
                } else {
                    match rhs {
                        IntOperand::Counter(id) => {
                            let slot = self.slot_for(id)?;
                            match symbol {
                                "=" => Op::CopyField(slot),
                                "+=" => Op::AddField(slot),
                                _ => Op::SubField(slot),
                            }
                        }
                        IntOperand::Value(n) => match symbol {
                            "++" => Op::Increment,
                            "--" => Op::Decrement,
                            "+=" => Op::AddInt(n),
                            "-=" => Op::AddInt(n.wrapping_neg()),
                            _ if n == 0 => Op::Zero,
                            _ => Op::SetInt(n),
                        },
                    }
                };
                self.expect(";")?;
                instructions.push(Instruction {
                    op,
                    target: target.into(),
                });
                continue;
            }
            if flags.contains_key(target) {
                self.expect("=")?;
                let op = if self.token() == "!" {
                    self.expect("!")?;
                    self.same_member(target)?;
                    Op::Flip
                } else if self.fixed_boolean()? {
                    Op::SetTrue
                } else {
                    Op::SetFalse
                };
                self.expect(";")?;
                instructions.push(Instruction {
                    op,
                    target: target.into(),
                });
                continue;
            }
            if !fields.contains_key(target) {
                return Err(format!("{pos}: unknown field {target}"));
            }
            self.expect(".")?;
            if matches!(self.token(), "x" | "y" | "alpha")
                || transform_field(self.token()).is_some()
            {
                let axis = self.token();
                self.expect(axis)?;
                let kind = self.number_operator()?;
                let value = self.number_rhs(kind)?;
                self.expect(";")?;
                instructions.push(Instruction {
                    op: if let Some(field) = transform_field(axis) {
                        Op::Transform { field, value }
                    } else if axis == "alpha" {
                        Op::Alpha(value)
                    } else {
                        Op::Position {
                            y: axis == "y",
                            value,
                        }
                    },
                    target: target.into(),
                });
                continue;
            }
            if self.token() == "value" && self.sliders.contains_key(target) {
                self.expect("value")?;
                self.expect("=")?;
                let n = self.fixed_integer()?;
                if !(0..=100).contains(&n) {
                    return Err(self.error("Expected a Slider value from 0 to 100"));
                }
                self.expect(";")?;
                instructions.push(Instruction {
                    op: Op::SetSlider(n as u8),
                    target: target.into(),
                });
                continue;
            }
            if matches!(self.token(), "choose" | "expanded") {
                let (list, caption) = self
                    .combo_boxes
                    .get(target)
                    .cloned()
                    .ok_or_else(|| self.error("Expected a ComboBox"))?;
                let op = if self.token() == "choose" {
                    self.expect("choose")?;
                    self.expect("(")?;
                    let TextOperand::Literal(value) = self.text_operand()? else {
                        return Err(self.error("Expected a constant option label"));
                    };
                    self.expect(")")?;
                    instructions.push(Instruction {
                        op: Op::Label(self.literal_slot(value)?),
                        target: caption,
                    });
                    Op::Hide
                } else {
                    self.expect("expanded")?;
                    self.expect("=")?;
                    if self.token() == "!" {
                        self.expect("!")?;
                        self.same_member(target)?;
                        self.expect(".")?;
                        self.expect("expanded")?;
                        Op::ToggleVisible
                    } else if self.fixed_boolean()? {
                        Op::Show
                    } else {
                        Op::Hide
                    }
                };
                self.expect(";")?;
                instructions.push(Instruction { op, target: list });
                continue;
            }
            if self.token() == "select" {
                if !self.radio_anchors.contains_key(target) {
                    return Err(self.error("select requires a RadioButton"));
                }
                for token in ["select", "(", ")", ";"] {
                    self.expect(token)?;
                }
                instructions.push(Instruction {
                    op: Op::SelectChoice,
                    target: self.check_marks[target].clone(),
                });
                continue;
            }
            if self.token() == "checked" {
                if self.radio_anchors.contains_key(target) {
                    return Err(self.error("use select() on a RadioButton"));
                }
                let mark = self
                    .check_marks
                    .get(target)
                    .cloned()
                    .ok_or_else(|| self.error("checked requires a CheckBox"))?;
                self.expect("checked")?;
                self.expect("=")?;
                let op = if self.token() == "!" {
                    self.expect("!")?;
                    self.same_member(target)?;
                    self.expect(".")?;
                    self.expect("checked")?;
                    Op::ToggleVisible
                } else if self.fixed_boolean()? {
                    Op::Show
                } else {
                    Op::Hide
                };
                self.expect(";")?;
                instructions.push(Instruction { op, target: mark });
                continue;
            }
            if self.token() == "enabled" {
                if !self.buttons.contains(target) {
                    return Err(format!("{pos}: {target} requires Button"));
                }
                self.expect("enabled")?;
                self.expect("=")?;
                let op = if self.token() == "!" {
                    self.expect("!")?;
                    self.same_member(target)?;
                    self.expect(".")?;
                    self.expect("enabled")?;
                    Op::ToggleEnabled
                } else if self.fixed_boolean()? {
                    Op::Enable
                } else {
                    Op::Disable
                };
                self.expect(";")?;
                instructions.push(Instruction {
                    op,
                    target: target.into(),
                });
                continue;
            }
            if self.token() == "visible" {
                self.expect("visible")?;
                self.expect("=")?;
                let op = match self.token() {
                    "true" => {
                        self.expect("true")?;
                        Op::Show
                    }
                    "false" => {
                        self.expect("false")?;
                        Op::Hide
                    }
                    "!" => {
                        self.expect("!")?;
                        self.same_member(target)?;
                        self.expect(".")?;
                        self.expect("visible")?;
                        Op::ToggleVisible
                    }
                    _ => self.visibility_test()?,
                };
                self.expect(";")?;
                instructions.push(Instruction {
                    op,
                    target: target.into(),
                });
                continue;
            }
            if self.token() == "text" {
                if !self.labels.iter().any(|id| id == target) {
                    return Err(self.error("text requires a Label"));
                }
                self.expect("text")?;
                if self.token() != "=" {
                    return Err(self.error("expected = for Label.text"));
                }
                let Op::Text(write) = self.text_write()? else {
                    unreachable!()
                };
                if !write.literal {
                    return Err(self.error("expected a constant String for Label.text"));
                }
                instructions.push(Instruction {
                    op: Op::Label(write.slot),
                    target: target.into(),
                });
                continue;
            }
            if self.token() == "moveBy" {
                self.expect("moveBy")?;
                self.expect("(")?;
                let x = self.movement_axis()?;
                self.expect(",")?;
                let y = self.movement_axis()?;
                self.expect(")")?;
                self.expect(";")?;
                use vetorim_bytecode::Axis;
                let op = match (x, y) {
                    (Axis::Pixels { value: dx }, Axis::Pixels { value: dy }) => {
                        Op::move_by(dx, dy).map_err(|e| format!("{pos}: {e}"))?
                    }
                    _ => Op::Shift { x, y },
                };
                instructions.push(Instruction {
                    op,
                    target: target.into(),
                });
                continue;
            }
            let op = match self.token() {
                "activate" if self.scene_groups.iter().any(|id| id == target) => Op::ActivateScene,
                "activate" => return Err(self.error("activate requires a SceneGroup")),
                "play" if self.videos.iter().any(|id| id == target) => Op::PlayVideo,
                "pause" if self.videos.iter().any(|id| id == target) => Op::PauseVideo,
                "reset" if self.videos.iter().any(|id| id == target) => Op::ResetVideo,
                "play" if self.sounds.iter().any(|id| id == target) => Op::StartSound,
                "stop" if self.sounds.iter().any(|id| id == target) => Op::StopSound,
                "stop" => return Err(self.error("stop requires Audio")),
                "playTree" => Op::PlayTree,
                "pauseTree" => Op::PauseTree,
                "resetTree" => Op::ResetTree,
                _ => self.token().parse::<Op>().map_err(|e| self.error(e))?,
            };
            if !matches!(
                op,
                Op::PlayVideo
                    | Op::PauseVideo
                    | Op::ResetVideo
                    | Op::StartSound
                    | Op::StopSound
                    | Op::Collect
                    | Op::ActivateScene
                    | Op::PlayTree
                    | Op::PauseTree
                    | Op::ResetTree
            ) && !fields[target]
            {
                return Err(self.error(format!("{target} requires MovieClip")));
            }
            self.expect(self.token())?;
            self.expect("(")?;
            self.expect(")")?;
            self.expect(";")?;
            instructions.push(Instruction {
                op,
                target: target.into(),
            });
        }
        self.expect("}")?;
        self.locals.clear();
        Ok(instructions)
    }
    fn own_field(&mut self, fields: &ClassFields<'a>) -> Result<(&'a str, Initial), String> {
        self.expect("this")?;
        self.expect(".")?;
        let name = self.id()?;
        let kind = *fields
            .get(name)
            .ok_or_else(|| self.error(format!("unknown instance field {name}")))?;
        Ok((name, kind))
    }

    fn data_method(
        &mut self,
        fields: &ClassFields<'a>,
        methods: &mut Methods<'a>,
    ) -> Result<(), String> {
        self.expect("function")?;
        let name = self.id()?;
        if fields.contains_key(name) || methods.contains_key(name) {
            return Err(self.error(format!("duplicate or inherited method {name}")));
        }
        if methods.len() >= 32 {
            return Err(self.error("maximum 32 methods per data class"));
        }
        for token in ["(", ")", ":", "void", "{"] {
            self.expect(token)?;
        }
        let mut body = Vec::new();
        while self.token() != "}" {
            if body.len() >= Program::LIMIT {
                return Err(self.error("maximum 16 updates per method"));
            }
            let (dest, kind) = self.own_field(fields)?;
            let update = match kind {
                Initial::Number(_) => {
                    let op = self.number_operator()?;
                    if self.token() == "this" {
                        let (src, Initial::Number(_)) = self.own_field(fields)? else {
                            return Err(self.error("expected Number field"));
                        };
                        Update::Number(op, src)
                    } else {
                        let n = self.number_expression(0, 0, &mut 64)?;
                        if op == Calculation::Div && n == 0. {
                            return Err(self.error("division by zero"));
                        }
                        Update::Fixed(Op::Numeric(Numeric::constant(op, n)))
                    }
                }
                Initial::Integer(_) => {
                    let op = self.token();
                    if !matches!(op, "++" | "--" | "=" | "+=" | "-=") {
                        return Err(self.error("expected int update"));
                    }
                    self.expect(op)?;
                    if op == "++" {
                        Update::Fixed(Op::Increment)
                    } else if op == "--" {
                        Update::Fixed(Op::Decrement)
                    } else if self.token() == "this" {
                        let (src, Initial::Integer(_)) = self.own_field(fields)? else {
                            return Err(self.error("expected int field"));
                        };
                        Update::Integer(op, src)
                    } else {
                        let n = self.constant_value()?;
                        Update::Fixed(match op {
                            "=" => Op::SetInt(n),
                            "+=" => Op::AddInt(n),
                            _ => Op::AddInt(n.wrapping_neg()),
                        })
                    }
                }
            };
            self.expect(";")?;
            body.push((dest, update));
        }
        if body.is_empty() {
            return Err(self.error("expected method updates"));
        }
        self.expect("}")?;
        methods.insert(name, body.into());
        Ok(())
    }

    fn instance_call(&mut self, output: &mut Vec<Instruction>) -> Result<bool, String> {
        if self.methods.is_empty() {
            return Ok(false);
        }
        let saved = self.rest;
        if self.token() == "this" {
            self.expect("this")?;
            self.expect(".")?;
        }
        let instance = self.token();
        if !self.methods.contains_key(instance) {
            self.rest = saved;
            return Ok(false);
        }
        self.expect(instance)?;
        self.expect(".")?;
        let name = self.id()?;
        if self.token() != "(" {
            self.rest = saved;
            return Ok(false);
        }
        self.expect("(")?;
        self.expect(")")?;
        self.expect(";")?;
        let body = self.methods[instance]
            .get(name)
            .ok_or_else(|| self.error(format!("unknown method {instance}.{name}")))?;
        if output.len() + body.len() > Program::LIMIT {
            return Err(self.error("method expansion exceeds 16 instructions"));
        }
        let slots = &self.instances[instance];
        for &(dest, action) in body.iter() {
            let op = match action {
                Update::Fixed(op) => op,
                Update::Integer(symbol, src) => {
                    let slot = self.slot_for(slots[src])?;
                    match symbol {
                        "=" => Op::CopyField(slot),
                        "+=" => Op::AddField(slot),
                        _ => Op::SubField(slot),
                    }
                }
                Update::Number(kind, src) => {
                    let slot = self
                        .numbers
                        .keys()
                        .position(|id| *id == slots[src])
                        .ok_or_else(|| self.error("missing Number field"))?;
                    Op::Numeric(Numeric::field(kind, slot as u8, 0))
                }
            };
            output.push(Instruction {
                target: slots[dest].into(),
                op,
            });
        }
        Ok(true)
    }

    // Resolve bases in source order. Flattening keeps handler lookup nonrecursive.
    fn data_classes(&mut self) -> Result<HashMap<&'a str, DataClass<'a>>, String> {
        let mut classes: HashMap<&str, DataClass<'a>> = HashMap::new();
        while self.token() == "class" {
            self.expect("class")?;
            let name = self.id()?;
            if classes.contains_key(name)
                || matches!(
                    name,
                    "int"
                        | "Number"
                        | "Boolean"
                        | "String"
                        | "Array"
                        | "Math"
                        | "Button"
                        | "Event"
                        | "TimerEvent"
                        | "Keyboard"
                        | "extends"
                )
            {
                return Err(self.error(format!("duplicate or reserved class {name}")));
            }
            let mut definition = if self.token() == "extends" {
                self.expect("extends")?;
                let base = self.id()?;
                classes
                    .get(base)
                    .ok_or_else(|| self.error(format!("expected earlier base class {base}")))?
                    .clone()
            } else {
                DataClass::default()
            };
            let DataClass { fields, methods } = &mut definition;
            self.expect("{")?;
            let mut in_methods = false;
            while self.token() != "}" {
                self.expect("public")?;
                if self.token() == "function" {
                    in_methods = true;
                    self.data_method(fields, methods)?;
                    continue;
                }
                if in_methods {
                    return Err(self.error("declare fields before methods"));
                }
                self.expect("var")?;
                let field = self.id()?;
                if fields.contains_key(field) || methods.contains_key(field) {
                    return Err(self.error(format!("duplicate or inherited field {field}")));
                }
                self.expect(":")?;
                let kind = self.token();
                if !matches!(kind, "int" | "Number") {
                    return Err(self.error("expected int or Number field"));
                }
                self.expect(kind)?;
                self.expect("=")?;
                let value = if kind == "int" {
                    Initial::Integer(self.constant_value()?)
                } else {
                    Initial::Number(Binary64::encode(self.number_expression(0, 0, &mut 64)?))
                };
                self.expect(";")?;
                fields.insert(field, value);
                let ints = fields
                    .values()
                    .filter(|v| matches!(v, Initial::Integer(_)))
                    .count();
                if ints > Program::COUNTER_LIMIT || fields.len() - ints > Program::NUMBER_LIMIT {
                    return Err(self.error("class exceeds numeric field limits"));
                }
            }
            if fields.is_empty() {
                return Err(self.error("expected class fields"));
            }
            self.expect("}")?;
            classes.insert(name, definition);
        }
        Ok(classes)
    }

    fn instantiate(&mut self, name: &'a str, fields: &ClassFields<'a>) -> Result<(), String> {
        if name == "Math" {
            return Err(self.error("reserved instance name Math"));
        }
        let kind = self.token();
        for token in [kind, "=", "new", kind, "(", ")", ";"] {
            self.expect(token)?;
        }
        let mut instance = HashMap::new();
        for (&field, initial) in fields {
            let slot = match *initial {
                Initial::Integer(value) => {
                    if self.counters.len() >= Program::COUNTER_LIMIT {
                        return Err(self.error("not enough int slots for instance"));
                    }
                    let id = self.slots[self.counters.len()].as_str();
                    self.counters.insert(id, value);
                    id
                }
                Initial::Number(value) => {
                    if self.numbers.len() >= Program::NUMBER_LIMIT {
                        return Err(self.error("not enough Number slots for instance"));
                    }
                    let id = self.slots[Program::COUNTER_LIMIT + self.numbers.len()].as_str();
                    self.numbers.insert(id, value);
                    id
                }
            };
            instance.insert(field, slot);
        }
        self.instances.insert(name, instance);
        Ok(())
    }
    fn controller(&mut self, scene: &HashMap<&str, bool>) -> Result<LocatedController, String> {
        self.skip()?;
        let classes = self.data_classes()?;
        self.expect("public")?;
        self.expect("class")?;
        let class = self.id()?;
        if classes.contains_key(class) {
            return Err(self.error("duplicate controller class"));
        }
        self.expect("{")?;
        let mut fields = HashMap::new();
        let mut flags = HashMap::new();
        let mut members = HashSet::from([class]);
        let mut public_counters = HashSet::new();
        loop {
            let private = self.token() == "private";
            self.expect(if private { "private" } else { "public" })?;
            if !private && self.token() == "function" {
                break;
            }
            let constant = private && self.token() == "const";
            self.expect(if constant { "const" } else { "var" })?;
            let at = self.error("field");
            let name = self.id()?;
            if !members.insert(name) {
                return Err(format!("{at}: duplicate member {name}"));
            }
            self.expect(":")?;
            if private
                && !constant
                && let Some(definition) = classes.get(self.token())
            {
                self.instantiate(name, &definition.fields)?;
                self.methods.insert(name, definition.methods.clone());
                continue;
            }
            if private && self.token() == "String" {
                self.expect("String")?;
                self.expect("=")?;
                let TextOperand::Literal(initial) = self.text_operand()? else {
                    return Err(self.error("expected constant String initializer"));
                };
                self.expect(";")?;
                if constant {
                    self.constants.insert(name, Constant::Text(initial));
                } else {
                    if self.texts.len() >= vetorim_bytecode::TEXT_FIELDS {
                        return Err(self.error("maximum 32 String fields"));
                    }
                    self.texts.insert(name, initial);
                }
                continue;
            }
            if constant {
                let kind = self.token();
                if !matches!(kind, "int" | "Boolean" | "Number") {
                    return Err(self.error("expected int, Boolean or Number constant"));
                }
                self.expect(kind)?;
                self.expect("=")?;
                let value = if kind == "Boolean" {
                    Constant::Boolean(self.boolean_literal()?)
                } else if kind == "Number" {
                    Constant::Number(self.number_expression(0, 0, &mut 64)?)
                } else {
                    Constant::Integer(self.constant_value()?)
                };
                self.expect(";")?;
                self.constants.insert(name, value);
                continue;
            }
            if private && self.token() == "Number" {
                if self.numbers.len() >= Program::NUMBER_LIMIT {
                    return Err(self.error("maximum 32 Number fields"));
                }
                self.expect("Number")?;
                self.expect("=")?;
                let value = self.number_expression(0, 0, &mut 64)?;
                self.expect(";")?;
                self.numbers.insert(name, Binary64::encode(value));
                continue;
            }
            if private && self.token() == "Array" {
                self.array_field(name)?;
                continue;
            }
            if self.token() == "int" {
                if !private {
                    public_counters.insert(name);
                }
                if self.counters.len() >= Program::COUNTER_LIMIT {
                    return Err(self.error("maximum 32 int fields"));
                }
                self.expect("int")?;
                self.expect("=")?;
                let value = self.fixed_integer()?;
                self.expect(";")?;
                self.counters.insert(name, value);
                continue;
            }
            if private {
                if flags.len() >= Program::FLAG_LIMIT {
                    return Err(self.error("maximum 32 Boolean fields"));
                }
                self.expect("Boolean")?;
                self.expect("=")?;
                let initial = self.fixed_boolean()?;
                self.expect(";")?;
                flags.insert(name, initial);
                continue;
            }
            let animated = scene
                .get(name)
                .ok_or_else(|| format!("{at}: unknown scene object {name}"))?;
            let clip = match self.token() {
                "Video" => {
                    self.videos.push(name.to_owned());
                    false
                }
                "Audio" => {
                    self.sounds.push(name.to_owned());
                    false
                }
                "Image" => {
                    self.images.push(name.to_owned());
                    false
                }
                "Label" => {
                    self.labels.push(name.to_owned());
                    false
                }
                "SceneGroup" => {
                    self.scene_groups.push(name.to_owned());
                    false
                }
                "MovieClip" if *animated => true,
                "MovieClip" => return Err(self.error(format!("{name} needs motion"))),
                "Sprite" => false,
                "CheckBox" | "RadioButton" if !*animated => {
                    if self.token() == "RadioButton" {
                        self.radio_anchors.insert(name.to_owned(), String::new());
                    }
                    self.buttons.insert(name);
                    self.check_marks.insert(name.to_owned(), String::new());
                    false
                }
                "CheckBox" | "RadioButton" => return Err(self.error("Expected a static control")),
                "TextInput" if !*animated => {
                    self.buttons.insert(name);
                    self.inputs.insert(name.to_owned(), String::new());
                    false
                }
                "TextInput" => return Err(self.error("TextInput requires a static field")),
                "Slider" if !*animated => {
                    self.buttons.insert(name);
                    self.sliders.insert(name.to_owned(), String::new());
                    false
                }
                "Slider" => return Err(self.error("Slider requires a static track")),
                "ComboBox" if !*animated => {
                    self.buttons.insert(name);
                    self.combo_boxes.insert(name.to_owned(), Default::default());
                    false
                }
                "ComboBox" => return Err(self.error("ComboBox requires a static layer")),
                "Button" if !*animated => {
                    self.buttons.insert(name);
                    false
                }
                "Button" => return Err(self.error(format!("{name} requires a static layer"))),
                _ => {
                    return Err(self.error(
                        "expected Sprite, Button, CheckBox, RadioButton, ComboBox, Slider, TextInput, Label, Image, Audio, Video, SceneGroup or MovieClip",
                    ));
                }
            };
            self.expect(self.token())?;
            self.expect(";")?;
            fields.insert(name, clip);
        }
        self.member_names = members.clone();
        self.reserve_storage()?;
        self.expect("function")?;
        self.expect(class)?;
        self.expect("(")?;
        self.expect(")")?;
        self.expect("{")?;
        let mut bindings = Vec::new();
        let mut periods = HashMap::new();
        let mut frame_events = HashSet::new();
        let mut labels = HashMap::new();
        let mut bound = HashSet::new();
        let mut arrows = std::collections::BTreeMap::new();
        let mut assigned = HashSet::new();
        let mut used = HashSet::new();
        while self.token() != "}" {
            let at = self.error("listener");
            let source = self.member()?;
            if !fields.contains_key(source) {
                return Err(format!("{at}: unknown field {source}"));
            }
            self.expect(".")?;
            if self.token() == "bindText" {
                self.expect("bindText")?;
                self.expect("(")?;
                let caption = self.member()?;
                self.expect(")")?;
                self.expect(";")?;
                if !self.inputs.get(source).is_some_and(String::is_empty)
                    || !self.labels.iter().any(|id| id == caption)
                    || self.inputs.values().any(|id| id == caption)
                {
                    return Err(self.error("Expected a TextInput and distinct Label"));
                }
                self.inputs.insert(source.to_owned(), caption.to_owned());
                continue;
            }
            if self.token() == "bindThumb" {
                self.expect("bindThumb")?;
                self.expect("(")?;
                let thumb = self.member()?;
                self.expect(")")?;
                self.expect(";")?;
                if !self.sliders.get(source).is_some_and(String::is_empty)
                    || fields.get(thumb) != Some(&false)
                    || self.buttons.contains(thumb)
                    || self
                        .labels
                        .iter()
                        .chain(&self.scene_groups)
                        .any(|id| id == thumb)
                    || self.sliders.values().any(|id| id == thumb)
                {
                    return Err(self.error("Expected a Slider and distinct Sprite thumb"));
                }
                self.sliders.insert(source.to_owned(), thumb.to_owned());
                continue;
            }
            if self.token() == "bindList" {
                self.expect("bindList")?;
                self.expect("(")?;
                let list = self.member()?;
                self.expect(",")?;
                let caption = self.member()?;
                self.expect(")")?;
                self.expect(";")?;
                if !self
                    .combo_boxes
                    .get(source)
                    .is_some_and(|(id, _)| id.is_empty())
                    || fields.get(list) != Some(&false)
                    || self.buttons.contains(list)
                    || self
                        .labels
                        .iter()
                        .chain(&self.scene_groups)
                        .any(|id| id == list)
                    || !self.labels.iter().any(|id| id == caption)
                    || self
                        .combo_boxes
                        .values()
                        .any(|(id, label)| id == list || label == caption)
                {
                    return Err(
                        self.error("Expected a ComboBox, distinct Sprite list and Label caption")
                    );
                }
                self.combo_boxes
                    .insert(source.to_owned(), (list.into(), caption.into()));
                continue;
            }
            if matches!(self.token(), "bindMark" | "bindChoice") {
                let choice = self.token() == "bindChoice";
                if choice != self.radio_anchors.contains_key(source) {
                    return Err(
                        self.error("Use bindChoice for RadioButton and bindMark for CheckBox")
                    );
                }
                self.expect(self.token())?;
                self.expect("(")?;
                let mark = self.member()?;
                if choice {
                    self.expect(",")?;
                    let anchor = self.member()?;
                    if !self.radio_anchors.contains_key(anchor) {
                        return Err(self.error("Expected a RadioButton anchor"));
                    }
                    self.radio_anchors
                        .insert(source.to_owned(), anchor.to_owned());
                }
                self.expect(")")?;
                self.expect(";")?;
                if !self.check_marks.get(source).is_some_and(String::is_empty)
                    || fields.get(mark) != Some(&false)
                    || self.buttons.contains(mark)
                    || self
                        .scene_groups
                        .iter()
                        .chain(&self.labels)
                        .any(|id| id == mark)
                    || self.check_marks.values().any(|id| id == mark)
                {
                    return Err(self.error("Expected a control and a distinct Sprite mark"));
                }
                self.check_marks.insert(source.to_owned(), mark.to_owned());
                continue;
            }
            if self.token() == "bindKey" {
                self.expect("bindKey")?;
                self.expect("(")?;
                self.expect("Keyboard")?;
                self.expect(".")?;
                let token = self.token();
                let key = match token {
                    "LEFT" => "left",
                    "RIGHT" => "right",
                    "UP" => "up",
                    "DOWN" => "down",
                    _ => return Err(self.error("expected LEFT, RIGHT, UP or DOWN")),
                };
                self.expect(token)?;
                self.expect(")")?;
                self.expect(";")?;
                if !assigned.insert(key) || arrows.insert(source.to_owned(), key).is_some() {
                    return Err(format!("{at}: duplicate arrow or shortcut for {source}"));
                }
                continue;
            }
            if !bound.insert(source) {
                return Err(format!("{at}: duplicate listener for {source}"));
            }
            self.expect("addEventListener")?;
            self.expect("(")?;
            let kind = self.token();
            let submit = self.inputs.contains_key(source);
            let event = match kind {
                "Event" if submit => "SUBMIT",
                _ if submit => return Err(self.error("Expected Event.SUBMIT for TextInput")),
                "MouseEvent" => "CLICK",
                "Event" => "ENTER_FRAME",
                "TimerEvent" => "TIMER",
                _ => return Err(self.error("expected MouseEvent, Event or TimerEvent")),
            };
            self.expect(kind)?;
            self.expect(".")?;
            let once = !submit && kind == "Event" && self.token() == "AT_FRAME";
            self.expect(if once { "AT_FRAME" } else { event })?;
            if once {
                frame_events.insert(source);
            }
            self.expect(",")?;
            let method = self.member()?;
            if kind != "MouseEvent" && !submit {
                if self.buttons.contains(source) || periods.len() >= Program::TIMED_LIMIT {
                    return Err(
                        self.error("expected at most eight timed listeners on non-Button fields")
                    );
                }
                let ms = if kind == "TimerEvent" || once {
                    self.expect(",")?;
                    u32::try_from(self.constant_value()?)
                        .map_err(|_| self.error("expected positive interval"))?
                } else {
                    Program::FRAME_MS
                };
                if once && self.token() == "," {
                    self.expect(",")?;
                    let TextOperand::Literal(label) = self.text_operand()? else {
                        return Err(self.error("Expected a constant frame label"));
                    };
                    if labels.values().any(|v| v == &label) {
                        return Err(self.error("Duplicate frame label"));
                    }
                    labels.insert(source, label);
                }
                periods.insert(source, (kind, ms));
            }
            self.expect(")")?;
            self.expect(";")?;
            bindings.push((source, method, at));
            used.insert(method);
        }
        if self.inputs.values().any(String::is_empty) {
            return Err(self.error("Every TextInput requires bindText"));
        }
        if self.sliders.values().any(String::is_empty) {
            return Err(self.error("Every Slider requires bindThumb"));
        }
        if self.combo_boxes.values().any(|(list, _)| list.is_empty()) {
            return Err(self.error("Every ComboBox requires bindList"));
        }
        for (name, mark) in &self.check_marks {
            if mark.is_empty() || bound.contains(mark.as_str()) || arrows.contains_key(mark) {
                return Err(self.error(format!("Control {name} needs one passive mark")));
            }
        }
        let mut choices = std::collections::BTreeMap::new();
        for (id, anchor) in &self.radio_anchors {
            if self.radio_anchors.get(anchor) != Some(anchor) {
                return Err(self.error("RadioButton anchor must reference itself"));
            }
            let group = choices
                .entry(anchor)
                .or_insert_with(|| vec![self.check_marks[anchor].clone()]);
            if id != anchor {
                group.push(self.check_marks[id].clone());
            }
        }
        let radio_groups = choices.into_values().collect();
        for &name in &self.buttons {
            if !bound.contains(name) {
                return Err(self.error(format!("Button {name} requires a click listener")));
            }
        }
        if bindings.is_empty() {
            return Err(self.error("expected a listener"));
        }
        self.expect("}")?;
        let mut result = HashMap::new();
        let mut handlers = HashMap::new();
        let mut helpers = std::collections::BTreeMap::new();
        while self.token() != "}" {
            self.expect("private")?;
            self.expect("function")?;
            let at = self.error("handler");
            let line = self.line();
            let name = self.id()?;
            if !members.insert(name) {
                return Err(format!("{at}: duplicate member {name}"));
            }
            self.expect("(")?;
            if !used.contains(name) {
                let mut parameters = Vec::new();
                if self.token() != ")" {
                    loop {
                        let offset = self.rest.len();
                        let param = self.id()?;
                        if self.member_names.contains(param)
                            || self.locals.contains_key(param)
                            || param == "Math"
                        {
                            return Err(self.error("duplicate or shadowed helper parameter"));
                        }
                        self.expect(":")?;
                        let kind = self.token();
                        if !matches!(kind, "int" | "Number") {
                            return Err(format!(
                                "{at}: unused handler {name} or invalid numeric parameter"
                            ));
                        }
                        self.expect(kind)?;
                        let slot = *self
                            .local_slots
                            .get(&offset)
                            .ok_or_else(|| self.error("missing parameter storage"))?;
                        parameters.push(slot);
                        self.locals.insert(param, slot);
                        if self.token() != "," {
                            break;
                        }
                        self.expect(",")?;
                    }
                }
                self.expect(")")?;
                self.expect(":")?;
                let kind = self.token();
                if !matches!(kind, "void" | "int" | "Number") {
                    return Err(self.error("expected void, int or Number return type"));
                }
                self.expect(kind)?;
                self.expect("{")?;
                let (instructions, result) = if kind == "void" {
                    let body = self.calls(&fields, &flags, &mut helpers)?;
                    if body.is_empty() {
                        return Err(format!("{at}: empty helper {name}"));
                    }
                    (body, None)
                } else {
                    self.expect("return")?;
                    let number = kind == "Number";
                    let op = self.value_op(number)?;
                    self.expect(";")?;
                    self.expect("}")?;
                    self.locals.clear();
                    (Vec::new(), Some((number, op)))
                };
                helpers.insert(
                    name,
                    Helper {
                        parameters,
                        instructions,
                        result,
                        used: false,
                        location: at,
                    },
                );
                continue;
            }
            let param = self.id()?;
            if fields.contains_key(param)
                || flags.contains_key(param)
                || self.constants.contains_key(param)
                || self.texts.contains_key(param)
                || self.numbers.contains_key(param)
                || self.instances.contains_key(param)
                || self.arrays.contains_key(param)
                || self.counters.contains_key(param)
                || helpers.contains_key(param)
            {
                return Err(self.error("event parameter shadows a field or helper"));
            }
            self.expect(":")?;
            let event_type = self.token();
            if !matches!(event_type, "MouseEvent" | "Event" | "TimerEvent") {
                return Err(self.error("expected event parameter type"));
            }
            self.expect(event_type)?;
            self.expect(")")?;
            self.expect(":")?;
            self.expect("void")?;
            self.expect("{")?;
            // Each receiver gets its own ordinary, type-checked program.
            // Reuse the source slice so diagnostics keep their original offsets.
            let body = self.rest;
            for &(source, _, ref registration) in
                bindings.iter().filter(|(_, method, _)| *method == name)
            {
                let expected = if self.inputs.contains_key(source) {
                    "Event"
                } else {
                    periods.get(source).map_or("MouseEvent", |(kind, _)| *kind)
                };
                if event_type != expected {
                    return Err(format!("{at}: {name} requires a {expected} parameter"));
                }
                let literal_count = self.literals.len();
                let helper_count = self.formulas.len();
                self.rest = body;
                self.event = Some((param, source));
                let (condition, open_block) = self.handler_prefix(&fields, &flags)?;
                let mut calls = self.calls(&fields, &flags, &mut helpers)?.into_iter();
                let first = calls
                    .next()
                    .ok_or_else(|| format!("{at}: empty primary block in {name}"))?;
                let branch = if open_block && self.token() == "else" {
                    self.expect("else")?;
                    self.expect("{")?;
                    Some(self.calls(&fields, &flags, &mut helpers)?)
                } else {
                    None
                };
                if open_block {
                    self.expect("}")?;
                }
                let mut declarations: Vec<_> = flags
                    .iter()
                    .map(|(&name, &initial)| Flag {
                        name: name.into(),
                        initial,
                    })
                    .collect();
                declarations.sort_by(|a, b| a.name.cmp(&b.name));
                let counters = self
                    .counters
                    .iter()
                    .map(|(&name, &initial)| vetorim_bytecode::Counter {
                        public: public_counters.contains(name),
                        name: name.into(),
                        initial,
                    })
                    .collect();
                let numbers = self
                    .numbers
                    .iter()
                    .map(|(&name, &initial)| NumberField {
                        name: name.into(),
                        initial,
                    })
                    .collect();
                let guard = condition.is_some() && branch.is_none();
                let bounds = self
                    .lengths
                    .iter()
                    .map(|(&name, &length)| {
                        Ok(vetorim_bytecode::Bound {
                            length: self.slot_for(length)?,
                            mask: self.array_mask(name)?,
                            number: self.fractional_arrays.contains(name),
                        })
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                let program = Program::assemble_storage(
                    first,
                    calls.collect(),
                    condition.map(|test| (test, branch.unwrap_or_default())),
                    declarations,
                    counters,
                    guard,
                    vetorim_bytecode::Storage {
                        numbers,
                        bounds,
                        formulas: self.formulas.clone(),
                        texts: self
                            .texts
                            .iter()
                            .map(|(&name, initial)| vetorim_bytecode::TextField {
                                name: name.into(),
                                initial: initial.clone(),
                            })
                            .collect(),
                        literals: self.literals.clone(),
                    },
                )
                .map_err(|e| format!("{at}: {e}"))?;
                let program = if let Some(&(_, ms)) = periods.get(source) {
                    (if frame_events.contains(source) {
                        program
                            .on_frame(ms)
                            .and_then(|p| match labels.remove(source) {
                                Some(label) => p.labeled(label),
                                None => Ok(p),
                            })
                    } else {
                        program.scheduled(ms)
                    })
                    .map_err(|e| format!("{registration}: {e}"))?
                } else {
                    program
                };
                if program.is_collect() && program.instructions().any(|(_, id)| id != source) {
                    return Err(format!("{registration}: collect must target {source}"));
                }
                handlers.insert(
                    source.to_owned(),
                    HandlerLocation {
                        method: name.into(),
                        line,
                    },
                );
                self.literals.truncate(literal_count);
                self.formulas.truncate(helper_count);
                result.insert(source.to_owned(), program);
            }
            self.event = None;
        }
        self.expect("}")?;
        if !self.rest.is_empty() {
            return Err(self.error("unexpected input after class"));
        }
        for (name, helper) in helpers {
            if !helper.used {
                return Err(format!("{}: unused helper {name}", helper.location));
            }
        }
        for (source, name, at) in bindings {
            if !result.contains_key(source) {
                return Err(format!("{at}: undefined handler {name}"));
            }
        }
        for id in arrows.keys() {
            if !result.contains_key(id) || periods.contains_key(id.as_str()) {
                return Err(format!("{id}: bindKey requires a click listener"));
            }
        }
        Ok(LocatedController {
            bindings: ScriptBindings {
                inputs: std::mem::take(&mut self.inputs),
                sliders: std::mem::take(&mut self.sliders),
                combo_boxes: std::mem::take(&mut self.combo_boxes),
                radio_groups,
                check_marks: std::mem::take(&mut self.check_marks),
                labels: std::mem::take(&mut self.labels),
                images: std::mem::take(&mut self.images),
                sounds: std::mem::take(&mut self.sounds),
                videos: std::mem::take(&mut self.videos),
                scene_groups: std::mem::take(&mut self.scene_groups),
                programs: result,
                arrows,
            },
            handlers,
        })
    }
}

/// Link by stable instance ID. The boolean indicates a timeline on that instance.
pub fn compile_script<'a>(
    text: &str,
    objects: impl IntoIterator<Item = (&'a str, bool)>,
) -> Result<HashMap<String, Program>, String> {
    let bindings = compile_controller(text, objects)?;
    if !bindings.inputs.is_empty() {
        return Err("Use compile_controller for text inputs".into());
    }
    if !bindings.sliders.is_empty() {
        return Err("Use compile_controller for sliders".into());
    }
    if !bindings.combo_boxes.is_empty() {
        return Err("Use compile_controller for combo boxes".into());
    }
    if !bindings.check_marks.is_empty() {
        return Err("Use compile_controller for checkboxes".into());
    }
    if !bindings.videos.is_empty() {
        return Err("Use compile_controller for video".into());
    }
    if !bindings.sounds.is_empty() {
        return Err("Use compile_controller for audio".into());
    }
    if !bindings.images.is_empty() {
        return Err("Use compile_controller for images".into());
    }
    if !bindings.labels.is_empty() {
        return Err("Use compile_controller for labels".into());
    }
    if !bindings.scene_groups.is_empty() {
        return Err("Use compile_controller for scene groups".into());
    }
    if !bindings.arrows.is_empty() {
        return Err("Use compile_controller for keyboard bindings".into());
    }
    Ok(bindings.programs)
}

/// Preserve both keyboard shortcuts and click programs for the scene linker.
pub fn compile_controller<'a>(
    text: &str,
    objects: impl IntoIterator<Item = (&'a str, bool)>,
) -> Result<ScriptBindings, String> {
    Ok(compile_with_locations(text, objects)?.bindings)
}

/// Compile and retain each listener owner's handler name and declaration line.
pub fn compile_with_locations<'a>(
    text: &str,
    objects: impl IntoIterator<Item = (&'a str, bool)>,
) -> Result<LocatedController, String> {
    if text.len() > MAX_BYTES {
        return Err("Script exceeds 65536 bytes".into());
    }
    let mut scene = HashMap::new();
    for (id, motion) in objects {
        if scene.insert(id, motion).is_some() {
            return Err(format!("Duplicate scene ID {id}"));
        }
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    // Private slots never alias a word the controller can reference.
    let mut slots = Vec::new();
    if text.contains("Array") || text.contains("var") || text.contains("function") {
        let mut scan = Parser {
            methods: Default::default(),
            instances: Default::default(),
            loop_index: None,
            locals: Default::default(),
            local_slots: Default::default(),
            member_names: Default::default(),
            texts: Default::default(),
            literals: Vec::new(),
            formulas: Vec::new(),
            cursors: Default::default(),
            lengths: Default::default(),
            fractional_arrays: Default::default(),
            arrays: Default::default(),
            numbers: Default::default(),
            slots: &[],
            text,
            rest: text,
            event: None,
            constants: HashMap::new(),
            check_marks: Default::default(),
            inputs: Default::default(),
            sliders: Default::default(),
            combo_boxes: Default::default(),
            radio_anchors: Default::default(),
            labels: Vec::new(),
            images: Vec::new(),
            sounds: Vec::new(),
            videos: Vec::new(),
            scene_groups: Vec::new(),
            buttons: Default::default(),
            counters: Default::default(),
        };
        let mut words = HashSet::new();
        scan.skip()?;
        while !scan.rest.is_empty() {
            let word = scan.token();
            words.insert(word);
            scan.expect(word)?;
        }
        slots = (0..)
            .map(|i| format!("vArray{i}"))
            .filter(|name| !words.contains(name.as_str()) && !scene.contains_key(name.as_str()))
            .take(Program::COUNTER_LIMIT + Program::NUMBER_LIMIT)
            .collect();
        let (integer, number) = slots.split_at_mut(Program::COUNTER_LIMIT);
        integer.sort_unstable();
        number.sort_unstable();
    }
    Parser {
        methods: Default::default(),
        instances: Default::default(),
        loop_index: None,
        locals: Default::default(),
        local_slots: Default::default(),
        member_names: Default::default(),
        texts: Default::default(),
        literals: Vec::new(),
        formulas: Vec::new(),
        cursors: Default::default(),
        lengths: Default::default(),
        fractional_arrays: Default::default(),
        arrays: Default::default(),
        numbers: Default::default(),
        slots: &slots,
        text,
        rest: text,
        event: None,
        constants: HashMap::new(),
        check_marks: Default::default(),
        inputs: Default::default(),
        sliders: Default::default(),
        combo_boxes: Default::default(),
        radio_anchors: Default::default(),
        labels: Vec::new(),
        images: Vec::new(),
        sounds: Vec::new(),
        videos: Vec::new(),
        scene_groups: Vec::new(),
        buttons: Default::default(),
        counters: Default::default(),
    }
    .controller(&scene)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SOURCE: &str = include_str!("../../../examples/flight.vts");
    const SCENE: [(&str, bool); 3] = [("envelope", true), ("basket", true), ("sun", false)];

    #[test]
    fn bounded_constants_and_pop_results() {
        let source = include_str!("../../../examples/undo-steps.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        let linked = compile(source).unwrap();
        for program in linked.programs.values() {
            // Two lengths, two int cells, seven named ints and two shared indices.
            assert_eq!(program.counters().len(), 13);
        }
        for bad in [
            "removed = lifts.pop();",
            "lastLift = steps.pop();",
            "removed = steps.pop(1);",
            "steps[0] = steps.pop();",
            "lifts[0] = lifts.pop();",
            "removed += steps.pop();",
            "removed = steps[2];",
            "removed = steps[-1];",
            "removed = steps[dy];",
            "removed = steps.pop() + 1;",
            "removed = steps.clear();",
        ] {
            assert!(
                compile(&source.replace("removed = this.steps.pop();", bad)).is_err(),
                "{bad}"
            );
        }
        assert!(compile(&source.replace("FIRST:int = 0", "FIRST:int = 2")).is_err());
        assert!(
            compile(&source.replace("steps[this.FIRST]", "steps[/* index */ this . FIRST]"))
                .is_ok()
        );
        let limited = source.replace(
            "steps:Array<int> = Array.withCapacity(2)",
            "steps:Array<int> = Array.withCapacity(22)",
        );
        assert!(
            compile(&limited)
                .err()
                .unwrap()
                .contains("no free int slot")
        );
        assert!(compile(&limited.replace("withCapacity(22)", "withCapacity(21)")).is_ok());
        let fixed = source.replace(
            "private var dx",
            "private var fixed:Array<int> = [3]; private var dx",
        );
        for bad in ["removed = fixed.pop();", "fixed[0] = steps.pop();"] {
            assert!(compile(&fixed.replace("removed = this.steps.pop();", bad)).is_err());
        }
    }

    #[test]
    fn bounded_arrays_require_typed_storage() {
        let source = include_str!("../../../examples/trail.vts");
        let mut scene = SCENE.to_vec();
        scene.push(("peak0", false));
        let compile = |text: &str| compile_controller(text, scene.clone());
        assert!(compile(source).is_ok());
        for bad in [
            "steps.push(dy);",
            "steps.push();",
            "steps.push(1,2);",
            "lifts.push(dx);",
            "steps.pop(1);",
            "steps.clear(0);",
            "steps.length = 1;",
            "steps.capacity++;",
            "steps.push(steps[3]);",
            "steps.push(-steps.length);",
        ] {
            assert!(
                compile(&source.replace("steps.push(dx);", bad)).is_err(),
                "{bad}"
            );
        }
        for bad in [
            "[]",
            "[2]",
            "Array.withCapacity(0)",
            "Array.withCapacity(-1)",
            "Array.withCapacity(32)",
            "Array.withCapacity(33)",
            "Array.withCapacity(2.5)",
        ] {
            assert!(
                compile(&source.replace("Array.withCapacity(3)", bad)).is_err(),
                "{bad}"
            );
        }
        let fixed = include_str!("../../../examples/palette-steps.vts");
        for bad in ["steps.push(2);", "lifts.pop();", "steps.clear();"] {
            assert!(
                compile_controller(&fixed.replace("this.steps.reverse();", bad), SCENE).is_err()
            );
        }
    }

    #[test]
    fn array_methods() {
        let source = include_str!("../../../examples/palette-steps.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        assert!(compile(source).is_ok());
        for bad in [
            "steps.fill();",
            "steps.fill(1, 2);",
            "steps.fill(true);",
            "steps.fill(1.5);",
            "steps.fill(lifts[0]);",
            "steps.reverse(1);",
            "steps[0].reverse();",
            "missing.fill(1);",
            "lifts.fill(steps[1]);",
            "lifts.fill(vArray10a);",
            "steps.fill(steps);",
            "steps.sort();",
            "steps.reverse().reverse();",
            "steps.fill(steps[3]);",
        ] {
            assert!(
                compile(&source.replace("this.steps.reverse();", bad)).is_err(),
                "{bad}"
            );
        }
        for op in [
            "steps.fill(steps[0]);",
            "steps.fill(steps.length);",
            "lifts.fill(0.25 * 2);",
            "lifts.fill(this.vArray32a);",
            "steps.fill(vArray10a);",
        ] {
            assert!(
                compile(&source.replace("this.steps.reverse();", op)).is_ok(),
                "{op}"
            );
        }
    }

    #[test]
    fn variable_number_indices() {
        let source = include_str!("../../../examples/stride.vts");
        assert!(compile_controller(source, SCENE).is_ok());
        for (old, new) in [
            ("steps[cursor] +=", "steps[steps[0]] +="),
            ("steps[cursor] +=", "steps[unknown] +="),
            ("steps[cursor] +=", "steps[cursor]++; last +="),
            ("last = Math.round(steps[cursor]);", "last = steps[cursor];"),
            (
                "steps[cursor] += this.gain[this.mode];",
                "steps[cursor] = cursor;",
            ),
            ("1.25, 2.5, 4.75", ""),
            ("Math.round(steps[cursor]), -1", "steps[cursor], -1"),
        ] {
            let bad = source.replace(old, new);
            assert_ne!(bad, source);
            assert!(compile_controller(&bad, SCENE).is_err(), "{new}");
        }
    }

    #[test]
    fn number_array_fields() {
        let source = include_str!("../../../examples/vector-step.vts");
        let compile = |s: &str| compile_controller(s, SCENE);
        let programs = compile(source).unwrap().programs;
        assert_eq!(programs["sun"].numbers().len(), 4);
        assert_eq!(programs["sun"].counters().len(), 4);
        let filled = |count: usize| {
            source.replace("public var axes", &format!(
            "private var a:Array<Number>=[{}]; private var b:Array<int>=[{}]; public var axes",
            vec!["1.5";count].join(","),vec!["0";28].join(",")))
        };
        let full = compile(&filled(28)).unwrap().programs;
        assert_eq!(full["sun"].numbers().len(), 32);
        assert_eq!(full["sun"].counters().len(), 32);
        assert!(compile(&filled(29)).is_err());
        for (old, new) in [
            ("velocity[X] += boost[0];", "velocity[X] = display[0];"),
            ("velocity[X] += boost[0];", "velocity[UNIT] += 0.25;"),
            ("velocity[X] += boost[0];", "velocity[boost[0]] += 1;"),
            ("velocity[X] += boost[0];", "velocity[2] = 5;"),
            ("velocity[X] += boost[0];", "velocity[0] = true;"),
            ("lastX = display[X];", "lastX = velocity[X];"),
            ("Math.round(velocity[X])", "Math.round(display[X])"),
            ("UNIT * 5", "UNIT / 0"),
        ] {
            let bad = source.replace(old, new);
            assert_ne!(source, bad);
            assert!(compile(&bad).is_err(), "{new}");
        }
    }

    #[test]
    fn timed_listeners() {
        let source = include_str!("../../../examples/sun-clock.vts");
        let scene = [("sun", false), ("basket", true), ("badge", false)];
        let compile = |value: &str| compile_controller(value, scene);
        let result = compile(source).unwrap();
        assert_eq!(result.programs["sun"].interval(), Some(20));
        assert_eq!(result.programs["badge"].interval(), Some(60));
        assert_eq!(result.programs["basket"].interval(), None);
        for (from, to) in [
            ("3 * 20", "0"),
            ("3 * 20", "-20"),
            ("3 * 20", "21"),
            ("3 * 20", "60020"),
            ("3 * 20", "frames"),
            ("sample, PERIOD", "sample"),
            ("event:TimerEvent", "event:Event"),
            ("event:Event", "event:MouseEvent"),
            ("basket.bindKey", "badge.bindKey"),
            ("badge:Sprite", "badge:Button"),
            ("Event.ENTER_FRAME, animate", "Event.ENTER_FRAME, sample"),
            ("pulses++;", "badge.collect();"),
            ("Event.ENTER_FRAME", "Event.CLICK"),
        ] {
            let bad = source.replace(from, to);
            assert_ne!(bad, source);
            assert!(compile(&bad).is_err(), "{to}");
        }
        assert!(compile(&source.replace("3 * 20", "60000")).is_ok());
    }

    #[test]
    fn inherited_methods() {
        let source = include_str!("../../../examples/flight-crew.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        let parsed = compile_with_locations(source, SCENE).unwrap();
        assert_eq!(
            parsed.handlers["sun"].line,
            source
                .lines()
                .position(|line| line.contains("function launch"))
                .unwrap()
                + 1
        );
        for (from, to) in [
            ("this.steps++;", "this.steps += this.speed;"),
            ("this.steps++;", "this.steps += this.missing;"),
            ("this.steps++;", "this.step();"),
            ("this.steps++;", "cycles++;"),
            ("this.steps++;", "this.cycles++;"),
            ("this.steps++;", "this.steps *= 2;"),
            (
                "this.distance += this.speed;",
                "this.distance += this.steps;",
            ),
            ("this.boost *= 2;", "this.boost /= 0;"),
            ("this.boost *= 2;", "this.boost = partner.boost;"),
            ("public function accelerate", "public function step"),
            ("public var boost", "public var step"),
            ("public function step()", "public function step(n:int)"),
            ("this.leader.step();", "this.leader.step(1);"),
            ("this.leader.step();", "this.leader.missing();"),
            ("this.leader.step();", "this.leader.steps();"),
            ("this.leader.step();", "cycles = leader.step();"),
        ] {
            assert!(compile(&source.replace(from, to)).is_err(), "{to}");
        }
        let unused = "class Unused {public var n:int = 1; public function bad():void{this.n = this.missing;}}";
        assert!(compile(&format!("{unused}{source}")).is_err());
        let expanded = source.replace("partner.step();", &"partner.step();".repeat(7));
        assert!(compile(&expanded).is_ok());
        let full = source.replace("partner.step();", &"partner.step();".repeat(9));
        assert!(compile(&full).unwrap_err().contains("maximum 16 calls"));
        let excessive = source.replace(
            "partner.step();",
            &format!("moves++;{}", "partner.step();".repeat(8)),
        );
        assert!(
            compile(&excessive)
                .unwrap_err()
                .contains("expansion exceeds")
        );
        let inline=source.replace("this.leader.step();","leader.steps++; leader.distance += leader.speed;")
            .replace("leader.accelerate();","leader.speed += leader.boost; leader.boost *= 2; leader.checkpoints += leader.steps;")
            .replace("partner.step();","partner.steps++; partner.distance += partner.speed;");
        assert_eq!(parsed.bindings.programs, compile(&inline).unwrap().programs);
    }

    #[test]
    fn typed_instances() {
        let source = include_str!("../../../examples/twin-drift.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        let parsed = compile_with_locations(source, SCENE).unwrap();
        assert_eq!(
            parsed.handlers["sun"].line,
            source
                .lines()
                .position(|line| line.contains("function advanceEast"))
                .unwrap()
                + 1
        );
        for (from, to) in [
            ("extends Motion", "extends Drift"),
            ("class Motion {", "class Motion extends Drift {"),
            ("class Motion {", "class Math {"),
            ("class Motion {", "class Motion { public var steps:int = 0;"),
            (
                "class Drift extends Motion {",
                "class Drift extends Motion { public var distance:Number = 0;",
            ),
            (
                "class Drift extends Motion {",
                "class Drift extends Motion { public var other:Motion = new Motion();",
            ),
            (
                "class Drift extends Motion {",
                "class Drift extends Motion { public var other:int = 1.5;",
            ),
            ("public class TwinDrift", "public class Motion"),
            ("new Drift()", "new Motion()"),
            ("new Drift()", "new Drift(1)"),
            ("new Drift()", "new Unknown()"),
            ("private var west:Drift", "public var west:Drift"),
            ("east.steps++;", "east = west;"),
            ("east.steps++;", "east.steps = west.speed;"),
            ("east.steps++;", "east.speed = west.steps;"),
            ("east.steps++;", "east.unknown++;"),
            ("east.steps++;", "var east:int = 0;"),
            (
                "advanceEast(event:MouseEvent)",
                "advanceEast(east:MouseEvent)",
            ),
            ("east.steps++;", "east.steps[0]++;"),
            ("east.steps++;", "east.steps.speed++;"),
            ("east.steps++;", "vArray0++;"),
        ] {
            assert!(compile(&source.replace(from, to)).is_err(), "{to}");
        }
        let extras = (0..15)
            .map(|i| format!("private var extra{i}:Drift = new Drift();"))
            .collect::<String>();
        assert!(
            compile(&source.replace(
                "public function TwinDrift",
                &format!("{extras} public function TwinDrift")
            ))
            .unwrap_err()
            .contains("not enough Number slots")
        );
        let mixed=source.replace("private var east:", "private var vArray0:int = 0; private var history:Array<Number> = Array.withCapacity(2); private var east:")
            .replace("east.steps++;","east.steps++; history.push(east.speed);");
        assert!(compile(&mixed).is_ok());
    }

    #[test]
    fn typed_transforms() {
        let source = include_str!("../../../examples/pivot.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        assert!(compile(source).is_ok());
        for (from, to) in [
            ("rotation += 90", "rotation += contacts"),
            ("scaleY *= -1", "scaley *= -1"),
            ("scaleX = factors[0]", "scaleX = true"),
            ("scaleX = factors[0]", "skew = factors[0]"),
            ("var angle:Number", "var angle:int"),
            ("this.envelope.scaleX", "this.envelope.scaleZ"),
        ] {
            assert!(compile(&source.replace(from, to)).is_err(), "{to}");
        }
    }
    #[test]
    fn local_positions() {
        let source = include_str!("../../../examples/local-position.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        assert!(compile(source).is_ok());
        for (from, to) in [
            ("sun.y -= 0.5", "sun.z = 1"),
            ("sun.y -= 0.5", "sun.x = "),
            ("sun.y -= 0.5", "missing.x = 1"),
            ("sun.y -= 0.5", "sun.x = hits"),
            ("height = this.basket.y", "height = this.basket.width"),
            ("height = this.basket.y", "hits = this.basket.x"),
            ("height = this.basket.y", "steps[0] = this.basket.x"),
            ("height = this.basket.y", "height = event.target.y"),
        ] {
            assert!(compile(&source.replace(from, to)).is_err(), "{to}");
        }
    }

    #[test]
    fn bounded_for_loops() {
        let source = include_str!("../../../examples/path-sum.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        assert!(compile(source).is_ok());
        for (from, to) in [
            ("i < offsets.length", "i < 33"),
            ("i < offsets.length", "i < -1"),
            ("i < offsets.length", "i <= 2"),
            ("i < offsets.length", "j < 2"),
            ("i < offsets.length", "i < i"),
            ("i++)", "i--)"),
            ("i++)", "j++)"),
            ("var k:int = 0", "var k:int = 1"),
            ("var k:int = 0", "var k:Number = 0"),
            ("removed++;", "k++;"),
            ("removed++;", "k = removed;"),
            (
                "removed++;",
                "for (var j:int = 0; j < 2; j++) { removed++; }",
            ),
            ("count = lifts.length;", "count = k;"),
            ("removed++;", "var k:int = 0;"),
            ("removed++;", "removed = this.k;"),
        ] {
            let bad = source.replace(from, to);
            assert_ne!(bad, source);
            assert!(compile(&bad).is_err(), "{to}");
        }
        for limit in ["0", "32", "count"] {
            assert!(
                compile(&source.replace("i < offsets.length", &format!("i < {limit}"))).is_ok()
            );
        }
    }
    #[test]
    fn typed_helper_contract() {
        let source = include_str!("../../../examples/scaled-steps.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        let programs = compile(source).unwrap().programs;
        assert_eq!(programs["sun"].instructions().count(), 16);
        for (from, to) in [
            ("draw(dx);", "draw();"),
            ("draw(dx);", "draw(dx, 1);"),
            ("draw(dx);", "draw(distance);"),
            ("draw(dx);", "sampled = draw(dx);"),
            ("draw(dx);", "pixels(distance);"),
            ("draw(dx);", "draw(pixels(distance));"),
            ("draw(dx);", "draw(dx); cursor++;"),
            ("return value * factor;", "return scale(value, factor);"),
            ("return value * factor;", "return this.value;"),
            ("return value * factor;", "return cursor;"),
            ("return value * factor;", "return value; factor += 1;"),
            ("value:Number, factor:Number", "value:Number, value:Number"),
            ("dx:int):void", "cursor:int):void"),
            ("dx:int):void", "dx:String):void"),
            (
                "sampled = pixels(steps[0] + 0.25);",
                "sampled = scale(1,2);",
            ),
            (
                "sampled = pixels(steps[0] + 0.25);",
                "steps[0] = scale(1,2);",
            ),
            ("sampled = pixels(steps[0] + 0.25);", "sampled = dx;"),
            ("steps[cursor], 2", "steps[cursor], cursor"),
            ("return Math.round(value);", "return value;"),
            ("return Math.round(value);", "return;"),
        ] {
            let bad = source.replace(from, to);
            assert_ne!(bad, source);
            assert!(compile(&bad).is_err(), "{to}");
        }
        let no_args = source
            .replace(
                "private function advance",
                "private function start():int { return 0; } private function advance",
            )
            .replace("cursor = 0;", "cursor = start();");
        assert!(compile(&no_args).is_ok());
        let with_array = source
            .replace(
                "scale(value:Number, factor:Number)",
                "scale(i:int, factor:Number)",
            )
            .replace("return value * factor;", "return steps[i] * factor;")
            .replace("scale(steps[cursor], 2)", "scale(cursor, 2)");
        assert!(compile(&with_array).is_ok());
    }
    #[test]
    fn numeric_local_scopes() {
        let source = include_str!("../../../examples/local-steps.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        let result = compile(source).unwrap();
        assert_eq!(
            result.programs["sun"].counters(),
            result.programs["basket"].counters()
        );
        assert_eq!(
            result.programs["sun"].numbers(),
            result.programs["basket"].numbers()
        );
        for bad in [
            "var dx:int = dx;",
            "var dx:int = this.dx;",
            "var dx:int;",
            "var dx:Number = cursor;",
            "var dx:int = heights[index];",
            "var dx:int = offsets[this.index];",
            "var dx:int = 0; var dx:int = 1;",
            "var dx:int = 1; this.dx++;",
            "var dx:int = 1; var cursor:int = 0;",
            "var dx:int = 1; var event:int = 0;",
            "var dx:int = 1; var rewind:int = 0;",
            "var dx:int = 1; var index:int = 0;",
        ] {
            assert!(
                compile(&source.replace("var dx:int = offsets[index];", bad)).is_err(),
                "{bad}"
            );
        }
        for (from, to) in [
            ("var next:int = 1;", "next = 1;"),
            ("var next:int = 1;", "var next:int = index;"),
            ("var dx:int = 1;", "var dx:int = cursor; marker = index;"),
            ("var index:int = cursor;", "dx++; var index:int = cursor;"),
        ] {
            assert!(compile(&source.replace(from, to)).is_err(), "{to}");
        }
        let basic = "public class Example { public var sun:Sprite; public function Example(){sun.addEventListener(MouseEvent.CLICK, run);} private function run(e:MouseEvent):void{ BODY } }";
        for size in [8, 9] {
            let code = (0..size)
                .map(|i| format!("var n{i}:int = 1;"))
                .collect::<String>();
            assert_eq!(compile(&basic.replace("BODY", &code)).is_ok(), size == 8);
        }
        for kind in ["int", "Number"] {
            let fields = (0..32)
                .map(|i| format!("private var a{i}:{kind} = 0;"))
                .collect::<String>();
            let full = basic
                .replace("public var sun:", &format!("{fields} public var sun:"))
                .replace("BODY", &format!("var x:{kind} = 1;"));
            assert!(compile(&full).err().unwrap().contains("no free"));
        }
        assert!(compile(&basic.replace("BODY","var vArray0:Number = 1.5; var vArray32:int = Math.ceil(vArray0); sun.moveBy(vArray32, 0);")).is_ok());
    }

    #[test]
    fn string_state_and_escaping() {
        let source = include_str!("../../../examples/launch-state.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        let compiled = compile(source).unwrap();
        assert_eq!(compiled.programs["sun"].texts().len(), 3);
        let escaped = source.replace(r#""Ready""#, r#""Ready://\"ok\"\\\n\t/*ok*/""#);
        let ok = compile(&escaped).unwrap();
        assert_eq!(
            ok.programs["sun"].texts()[1].initial,
            "Ready://\"ok\"\\\n\t/*ok*/"
        );
        for bad in [
            r#""unknown\q""#,
            r#""unclosed"#,
            "\"line\nbreak\"",
            "1",
            "true",
            "sun",
            "phase",
        ] {
            assert!(
                compile(&source.replace(r#""Ready""#, bad)).is_err(),
                "{bad}"
            );
        }
        for bad in [
            "phase = 0;",
            "phase += launches;",
            "phase++;",
            "launches = phase;",
            "message = sun;",
            "message = phase + phase;",
            "READY = phase;",
            "message = saved.length;",
        ] {
            assert!(
                compile(&source.replace("saved = this.message;", bad)).is_err(),
                "{bad}"
            );
        }
        for bad in [
            "message > saved",
            "message === 1",
            "message == sun",
            "message == true",
            "message == letters",
        ] {
            assert!(
                compile(&source.replace("message === saved", bad)).is_err(),
                "{bad}"
            );
        }
        for n in [256, 257] {
            assert_eq!(
                compile(&source.replace("Ready", &"\u{1f680}".repeat(n))).is_ok(),
                n == 256
            );
        }
    }
    #[test]
    fn fractional_conditions() {
        let source = include_str!("../../../examples/shuttle.vts");
        let scene = [("sun", false), ("badge", false), ("basket", true)];
        let compile = |condition: &str| {
            compile_controller(&source.replace("progress !== -0.0", condition), scene)
        };
        for op in ["==", "===", "!=", "!==", "<", "<=", ">", ">="] {
            for other in ["Math.max(0.5, 1 / 4)", "this.bounds[1]", "velocity"] {
                assert!(
                    compile(&format!("this.progress {op} {other}")).is_ok(),
                    "{op} {other}"
                );
            }
        }
        for condition in [
            "progress",
            "!progress > 0",
            "progress >= turns",
            "progress == true",
            "progress == 1 / 0",
            "progress > 0 < 1",
            "progress >= bounds[turns]",
            "progress == velocity + 1",
            "turns == progress",
            "progress < bounds[2]",
        ] {
            assert!(compile(condition).is_err(), "{condition}");
        }
    }

    #[test]
    fn number_math_functions() {
        let source = include_str!("../../../examples/speed-limit.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        assert!(compile(source).is_ok());
        for bad in [
            "Math.abs()",
            "Math.abs(1,2)",
            "Math.max(speed)",
            "Math.min(1,2,3)",
            "Math.min(speed,count)",
            "Math.max(true,speed)",
            "Math.abs(history)",
            "Math.min(speed,1/0)",
            "Math.max(0, Math.abs(missing))",
        ] {
            assert!(
                compile(&source.replace("Math.abs(speed)", bad)).is_err(),
                "{bad}"
            );
        }
        // 15 fields + 14 additions + 225 abs calls = 254 steps before extras.
        for extra in [1, 2] {
            let expression = (0..15)
                .map(|i| {
                    let n = 15 + usize::from(i < extra);
                    format!("{}speed{}", "Math.abs(".repeat(n), ")".repeat(n))
                })
                .collect::<Vec<_>>()
                .join(" + ");
            let result = compile(&source.replace(
                "speed = Math.max(-2, -history[1]);",
                &format!("speed = {expression};"),
            ));
            if extra == 1 {
                assert!(
                    result.unwrap().programs["basket"]
                        .formulas()
                        .iter()
                        .any(|s| s.len() == 255)
                );
            } else {
                assert!(result.err().unwrap().contains("maximum 255 compiled steps"));
            }
        }
        for depth in [16, 17] {
            let nested = format!("{}speed{}", "Math.abs(".repeat(depth), ")".repeat(depth));
            assert_eq!(
                compile(&source.replace("Math.abs(speed)", &nested)).is_ok(),
                depth == 16
            );
        }
        let scalar = include_str!("../../../examples/odometer.vts");
        for (expr, expected) in [
            ("Math.abs(-0.0)", 0.0f64),
            ("Math.min(-0.0,0)", -0.0),
            ("Math.min(0,-0.0)", -0.0),
            ("Math.max(0,-0.0)", 0.0),
            ("Math.max(-0.0,0)", 0.0),
        ] {
            let result = compile_script(&scalar.replace("1.0 / 4", expr), SCENE).unwrap();
            assert_eq!(
                result["sun"].numbers()[1].initial.value().to_bits(),
                expected.to_bits()
            );
        }
    }

    #[test]
    fn live_formulas_and_scalar_numbers() {
        let source = include_str!("../../../examples/acceleration.vts");
        let compile = |text: &str| compile_controller(text, SCENE);
        let links = compile(source).unwrap();
        assert!(links.programs["sun"].formulas().len() >= 4);
        for bad in [
            "speed / (3 - 3)",
            "speed * pixels",
            "speed + true",
            "speed + samples",
            "speed + samples[3]",
            "speed + dt *",
            "speed + missing",
        ] {
            assert!(
                compile(&source.replace("speed * dt", bad)).is_err(),
                "{bad}"
            );
        }
        let scalar = include_str!("../../../examples/odometer.vts");
        let update = |value: &str| {
            compile_script(
                &scalar.replace("distance += this.step;", &format!("distance += {value};")),
                SCENE,
            )
        };
        assert!(update("this.step * 0.5 + distance").is_ok());
        assert!(update("this.step").unwrap()["sun"].formulas().is_empty());
        assert!(update(&vec!["-step"; 64].join(" + ")).is_ok());
        assert!(update(&vec!["step"; 65].join(" + ")).is_err());
        assert!(compile(&source.replace("speed:Number = 1.0", "speed:Number = dt + 1")).is_err());
        assert!(compile(&source.replace("Array<Number>", "Array<Array<Number>>")).is_err());
    }

    #[test]
    fn live_number_fields() {
        let source = include_str!("../../../examples/odometer.vts");
        let programs = compile_script(source, SCENE).unwrap();
        assert_eq!(programs["sun"].numbers(), programs["basket"].numbers());
        assert_eq!(programs["sun"].numbers()[1].initial.value(), 0.25);
        for (old, new) in [
            ("private var step", "public var step"),
            ("event:MouseEvent", "step:MouseEvent"),
            ("distance += this.step;", "distance += nearest;"),
            ("distance += this.step;", "distance /= 0.0;"),
            ("distance += this.step;", "distance = true;"),
            ("distance += this.step;", "distance = this.step + nearest;"),
            (
                "nearest = Math.round(this.distance);",
                "nearest = distance;",
            ),
            (
                "lower = Math.floor(distance);",
                "lower += Math.floor(distance);",
            ),
            ("step:Number = 1.0 / 4", "step:Number = distance"),
        ] {
            let bad = source.replace(old, new);
            assert_ne!(source, bad);
            assert!(compile_script(&bad, SCENE).is_err(), "{new}");
        }
        let fields = (0..31)
            .map(|n| format!("private var x{n}:Number = 0.0;"))
            .collect::<String>();
        assert!(
            compile_script(
                &source.replace("private var step", &format!("{fields} private var step")),
                SCENE
            )
            .is_err()
        );
    }

    #[test]
    fn fractional_pixel_conversion() {
        let source = include_str!("../../../examples/fractional.vts");
        let base = compile_controller(source, SCENE).unwrap().programs;
        let signed = source
            .replace("2.5", "+2.5")
            .replace("this.SCALE * UNITS", "+this.SCALE * +UNITS")
            .replace("Math.round(STEP)", "Math.round(+(STEP / 1))");
        assert_eq!(base, compile_controller(&signed, SCENE).unwrap().programs);
        let folded = source
            .replace("Math.floor(STEP)", "7")
            .replace("Math.ceil(STEP)", "8")
            .replace("Math.round(STEP)", "8")
            .replace("Math.round(RISE)", "-4");
        assert_eq!(base, compile_controller(&folded, SCENE).unwrap().programs);
        for (expr, expected) in [
            ("Math.round(-1.5)", -1),
            ("Math.round(-0.5)", 0),
            ("Math.round(0.49999999999999994)", 0),
            ("Math.round(0.5)", 1),
            ("Math.floor(-1.1)", -2),
            ("Math.ceil(-1.1)", -1),
            ("Math.round(1 + 6 / 2 * 4 - 3)", 10),
            ("Math.floor(2147483647.5)", i32::MAX),
            ("Math.ceil(-2147483648.5)", i32::MIN),
        ] {
            let code = source.replace("distance:int = 0", &format!("distance:int = {expr}"));
            let compiled = compile_controller(&code, SCENE).unwrap().programs;
            let score = compiled["sun"]
                .counters()
                .iter()
                .find(|c| c.public)
                .unwrap();
            assert_eq!(score.initial, expected, "{expr}");
        }
    }

    #[test]
    fn fractional_type_and_range_errors() {
        let source = include_str!("../../../examples/fractional.vts");
        for bad in [
            "1 / 0",
            "1 / -0.0",
            "true",
            "sun",
            "2.",
            ".5",
            "00.5",
            "1 . 5",
            "1e4",
            "NaN",
            "Infinity",
            "2.5.2",
            "Math.round(1.5)",
            "UNITS / (2 - 2)",
            &"9".repeat(400),
            &format!("{} * 100.0", "9".repeat(308)),
            &format!("{}1{}", "(".repeat(17), ")".repeat(17)),
            &format!("{}1", "1+".repeat(64)),
        ] {
            assert!(
                compile_controller(&source.replace("2.5", bad), SCENE).is_err(),
                "{bad}"
            );
        }
        for bad in [
            "STEP",
            "2.5",
            "Math.round(2147483647.5)",
            "Math.floor(-2147483648.1)",
            "-Math.ceil(-2147483648.5)",
            "Math.ceil(bounds[0])",
            "Math.round(distance)",
            "Math.round(true)",
            "Math.abs(-1)",
        ] {
            assert!(
                compile_controller(&source.replace("Math.round(STEP)", bad), SCENE).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn typed_array_slots() {
        let source = include_str!("../../../examples/inventory.vts");
        let compiled = compile_script(source, SCENE).unwrap();
        let commented = format!("/* vArray0 */ // vArray1\n{source}");
        assert_eq!(compiled, compile_script(&commented, SCENE).unwrap());
        let slots = compiled["sun"].counters();
        assert_eq!(slots.len(), 3);
        assert_eq!(slots, compiled["basket"].counters());
        assert_eq!(slots.iter().filter(|x| x.public).count(), 1);
        let compact = source
            .replace("Array<int> = ", "Array<int>=")
            .replace("items[GOLD]", "this.items[this.GOLD]");
        assert_eq!(compiled, compile_script(&compact, SCENE).unwrap());
        let other = source.replace("private const GOLD", "private var vArray0:int = 4; private var more:Array<int> = [9]; private const GOLD")
            .replace("score = items[GOLD];", "more[0] = items[GOLD]; score = more[0];");
        let slots = compile_script(&other, SCENE).unwrap();
        assert_eq!(slots["sun"].counters().len(), 5);
        assert!(
            slots["sun"]
                .counters()
                .iter()
                .any(|c| c.name == "vArray0" && c.initial == 4)
        );
        let empty = source
            .replace(
                "private const GOLD",
                "private var empty:Array<int> = []; private const GOLD",
            )
            .replace("score:int = 0", "score:int = empty.length");
        assert_eq!(compiled, compile_script(&empty, SCENE).unwrap());
        let limit = source.replace("[1, 2 * 3]", &format!("[{}1]", "1,".repeat(30)));
        assert_eq!(
            compile_script(&limit, SCENE).unwrap()["sun"]
                .counters()
                .len(),
            32
        );
        assert!(compile_script(&limit.replace("[1,1,", "[1,1,1,"), SCENE).is_err());
    }

    #[test]
    fn live_array_indices() {
        let source = include_str!("../../../examples/carousel.vts");
        let code = compile_script(source, SCENE).unwrap();
        assert!(
            matches!(code["sun"].instructions().next().unwrap().0, Op::Indexed(a) if a.read != 0 && a.write != 0 && a.read & a.write == 0)
        );
        for (before, after) in [
            ("[1, 2, 3]", "[]"),
            ("cursor:int = 0", "cursor:Boolean = true"),
            (
                "score = items[cursor];",
                "if (items[cursor] == 1) { score++; }",
            ),
            ("score = items[cursor];", "score = items[bonus[cursor]];"),
            ("cursor++;", "sun.visible = items[cursor] > 0;"),
            ("cursor++;", "sun.moveBy(items[cursor] + 1, 0);"),
        ] {
            let bad = source.replace(before, after);
            assert_ne!(bad, source);
            assert!(compile_script(&bad, SCENE).is_err(), "{after}");
        }
    }

    #[test]
    fn typed_array_rejections() {
        let source = include_str!("../../../examples/inventory.vts");
        for (before, after) in [
            ("Array<int>", "Array<Boolean>"),
            ("[1, 2 * 3]", "[true]"),
            ("[1, 2 * 3]", "[1,]"),
            ("[1, 2 * 3]", "[2147483647 + 1]"),
            ("items[GOLD]", "items[2]"),
            ("items[GOLD]", "items[sun]"),
            ("items[GOLD]", "items[-1]"),
            ("items[GOLD]", "items[00]"),
            ("items[GOLD]", "items[items[0]]"),
            ("items[GOLD]", "score[0]"),
            ("items[0]++;", "items.length++;"),
            ("items[0]++;", "vArray0++;"),
            ("items[0]++;", "items++;"),
            ("event:MouseEvent", "items:MouseEvent"),
            ("private var items", "public var items"),
            ("GOLD:int = 1", "GOLD:int = -1"),
            ("score:int = 0", "score:int = items[0]"),
        ] {
            let bad = source.replace(before, after);
            assert_ne!(bad, source);
            assert!(compile_script(&bad, SCENE).is_err(), "{after}");
        }
    }

    #[test]
    fn typed_button_bindings() {
        let scene = [("first", false), ("second", false)];
        let text = r#"public class Button {
            public var first:Button;
            public var second:Button;
            public function Button(){
                first.addEventListener(MouseEvent.CLICK, tap);
                second.addEventListener(MouseEvent.CLICK, tap);
            }
            private function tap(e:MouseEvent):void {
                if (e.currentTarget.enabled === true) {
                    e.currentTarget.enabled = !e.currentTarget.enabled;
                } else { this.first.enabled = false; }
            }
        }"#;
        let result = compile_script(text, scene).unwrap();
        for (id, _) in scene {
            assert_eq!(
                result[id].instructions().next(),
                Some((Op::ToggleEnabled, id))
            );
            assert_eq!(result[id].expression().unwrap(), [Term::Enabled(id.into())]);
            assert_eq!(result[id].otherwise()[0].op, Op::Disable);
        }
        assert!(compile_script(text, [("first", true), ("second", false)]).is_err());
        for (from, to) in [
            ("second:Button", "second:Sprite"),
            ("public var second", "private var second"),
            ("second.addEventListener(MouseEvent.CLICK, tap);", ""),
            ("!e.currentTarget.enabled", "!first.enabled"),
            ("!e.currentTarget.enabled", "e.currentTarget.enabled"),
            ("!e.currentTarget.enabled", "1"),
            ("!e.currentTarget.enabled", "!e.currentTarget.visible"),
            ("this.first.enabled = false", "first.play()"),
            ("first:Button", "first:Sprite"),
            (
                "e.currentTarget.enabled === true",
                "e.currentTarget.enabled > 0",
            ),
        ] {
            assert!(
                compile_script(&text.replace(from, to), scene).is_err(),
                "{to}"
            );
        }
    }

    #[test]
    fn private_helpers() {
        let src = include_str!("../../../examples/dispatch.vts");
        let explicit = src.replace("clicks++;", "clicks++; clicks += 2;");
        let factored=src.replace("clicks++;","this.countClick();")
            .replace("private function toggleTrack", "private function countClick():void { clicks++; clicks += 2; }\n    private function toggleTrack");
        let located = compile_with_locations(&factored, SCENE).unwrap();
        let plain = compile_controller(&explicit, SCENE).unwrap();
        assert_eq!(located.bindings.programs, plain.programs);
        assert_eq!(located.bindings.arrows, plain.arrows);
        assert_eq!(located.handlers.len(), 3);
        for id in ["envelope", "basket"] {
            assert_eq!(located.handlers[id].line, 16);
            assert_eq!(located.handlers[id].method, "toggleTrack");
        }
        let shared_collect = factored
            .replace("event.currentTarget.toggle();", "")
            .replace("clicks++; clicks += 2;", "envelope.collect();");
        assert!(compile_controller(&shared_collect, SCENE).is_err());
    }

    #[test]
    fn helper_contract() {
        let make = |body: &str, call: &str| {
            SOURCE.replace("envelope.toggle();", call).replace(
                "private function toggleFlight",
                &format!(
                    "private function update():void {{ {body} }}\nprivate function toggleFlight"
                ),
            )
        };
        let compile = |body: &str, call: &str| compile_script(&make(body, call), SCENE);
        let guarded = "if (basket.playing) { return; } update();";
        assert_eq!(
            compile("envelope.pause();", guarded).unwrap(),
            compile_script(
                &SOURCE.replace(
                    "envelope.toggle();",
                    &guarded.replace("update();", "envelope.pause();")
                ),
                SCENE
            )
            .unwrap()
        );
        let branch = "if (basket.playing) { update(); } else { this.update(); }";
        for n in [8, 9] {
            let body = "envelope.toggle();".repeat(n);
            assert_eq!(compile(&body, branch).is_ok(), n == 8);
            assert_eq!(compile(&body, "update(); update();").is_ok(), n == 8);
        }
        assert!(compile("envelope.collect();", "update();").is_ok());
        for body in [
            "",
            "update();",
            "this.update();",
            "event.currentTarget.pause();",
            "if (basket.playing) { envelope.pause(); }",
            "return;",
            "sun.play();",
            "basket.collect();",
        ] {
            assert!(compile(body, "update();").is_err(), "{body}");
        }
        for call in [
            "envelope.play();",
            "update(1);",
            "update(event);",
            "update(); toggleFlight();",
            "this.update(); missing();",
            "update()",
            "update(); this.update(event);",
        ] {
            assert!(compile("basket.pause();", call).is_err(), "{call}");
        }
        let valid = make("basket.pause();", "update();");
        for (from, to) in [
            ("update():void", "update(n:int):void"),
            ("update():void", "update():int"),
            ("update():void", "update(e:MouseEvent):void"),
            ("update():void", "sun():void"),
            (
                "update():void",
                "update():void { basket.pause(); } private function update():void",
            ),
            ("toggleFlight(event:", "toggleFlight(update:"),
            ("CLICK, toggleFlight", "CLICK, update"),
            (
                "private function update",
                "private function run():void { basket.play(); } private function update",
            ),
            ("basket.pause();", "run();"),
        ] {
            assert!(
                compile_script(&valid.replace(from, to), SCENE).is_err(),
                "{to}"
            );
        }
        let nested=valid.replace("private function update():void { basket.pause(); }",
            "private function run():void { basket.pause(); } private function update():void { run(); }");
        assert!(compile_script(&nested, SCENE).is_err());
        let late = SOURCE.replace("envelope.toggle();", "update();").replace(
            "private function toggleBasket",
            "private function update():void { basket.pause(); } private function toggleBasket",
        );
        assert!(compile_script(&late, SCENE).is_err());
    }

    #[test]
    fn early_return_guards() {
        let compile =
            |body: &str| compile_script(&SOURCE.replace("envelope.toggle();", body), SCENE);
        let guarded = compile("if (event.currentTarget.playing) { return; } if (sun.visible) { return; } basket.play();").unwrap();
        let explicit =
            compile("if (!(envelope.playing || sun.visible)) { basket.play(); }").unwrap();
        assert_eq!(guarded, explicit);
        let guard = "if (sun.visible) { return; }";
        for body in [
            "return;",
            "if (sun.visible) { return; }",
            "if (sun.visible) { return 1; } basket.play();",
            "if (sun.visible) return; basket.play();",
            "if (sun.visible) { return; sun.visible = false; } basket.play();",
            "if (sun.visible) { return; } else { basket.play(); }",
            "if (sun.visible) { return; } if (sun.visible) { basket.play(); }",
            "if (sun.visible) { return; } envelope.collect();",
            "basket.play(); return;",
            "if (sun.visible) { if (sun.visible) { return; } } basket.play();",
        ] {
            assert!(compile(body).is_err(), "{body}");
        }
        assert!(compile(&format!("{}basket.play();", guard.repeat(15))).is_ok());
        assert!(compile(&format!("{}basket.play();", guard.repeat(16))).is_err());
        assert!(compile(&format!("{guard}{}", "basket.play();".repeat(16))).is_ok());
        assert!(compile(&format!("{guard}{}", "basket.play();".repeat(17))).is_err());
    }

    #[test]
    fn shared_event_receivers() {
        let source = r#"public class Shared {
            public var envelope:MovieClip;
            public var basket:MovieClip;
            public var sun:Sprite;
            public function Shared() {
                envelope.addEventListener(MouseEvent.CLICK, change);
                basket.addEventListener(MouseEvent.CLICK, change);
            }
            private function change(e:MouseEvent):void {
                if (e.currentTarget.playing && e.currentTarget.visible && sun.hitTestObject(e.currentTarget)) {
                    e.currentTarget.pause();
                } else {
                    e.currentTarget.visible = !e.currentTarget.visible;
                }
            }
        }"#;
        let compiled = compile_script(source, SCENE).unwrap();
        for id in ["envelope", "basket"] {
            assert_eq!(compiled[id].instructions().next(), Some((Op::Pause, id)));
            assert_eq!(compiled[id].otherwise()[0].target, id);
            assert!(compiled[id].overlap_targets().any(|name| name == id));
        }
        for (from, to) in [
            ("basket.add", "sun.add"),
            ("e.currentTarget.pause()", "e.target.pause()"),
            ("e.currentTarget.pause()", "event.currentTarget.pause()"),
            ("e.currentTarget.pause()", "this.e.currentTarget.pause()"),
            ("e.currentTarget.pause()", "e.pause()"),
            ("!e.currentTarget.visible", "!envelope.visible"),
            ("e.currentTarget.visible =", "e.currentTarget ="),
            ("e.currentTarget.pause()", "e.currentTarget = 1"),
            (
                "e.currentTarget.pause()",
                "e.currentTarget.currentTarget.pause()",
            ),
        ] {
            assert!(
                compile_script(&source.replace(from, to), SCENE).is_err(),
                "{to}"
            );
        }
        let mixed = source
            .replace("basket.add", "sun.add")
            .replace("e.currentTarget.playing && ", "")
            .replace("e.currentTarget.pause()", "e.currentTarget.moveBy(1, 2)");
        assert!(compile_script(&mixed, SCENE).is_ok());
        assert!(
            compile_script(
                &mixed.replace(
                    "e.currentTarget.visible = !e.currentTarget.visible",
                    "e.currentTarget.play()"
                ),
                SCENE
            )
            .is_err()
        );
        let collect = format!(
            "{} e.currentTarget.collect(); }} }}",
            source.split_once("if (").unwrap().0
        );
        let programs = compile_script(&collect, SCENE).unwrap();
        assert!(programs["basket"].is_collect());
        assert!(compile_script(&collect.replace("e.currentTarget", "envelope"), SCENE).is_err());
    }

    #[test]
    fn explicit_controller_members() {
        let script = r#"public class Flight {
            public var envelope:MovieClip;
            public var sun:Sprite;
            private var ready:Boolean = true;
            private var count:int = 0;
            public function Flight() {
                this.sun.bindKey(Keyboard.LEFT);
                this.sun.addEventListener(MouseEvent.CLICK, this.launch);
            }
            private function launch(event:MouseEvent):void {
                if (this.ready && this.count < 2 && this.envelope.hitTestObject(this.sun)) {
                    this.ready = !this.ready;
                    this.count++;
                    this.envelope.visible = !this.envelope.visible;
                    this.envelope.play();
                }
            }
        }"#;
        let implicit = compile_controller(&script.replace("this.", ""), SCENE).unwrap();
        for variant in [
            script.to_owned(),
            script.replace("this.", "this // controller\n . "),
            script.replace("!this.", "!"),
        ] {
            let explicit = compile_controller(&variant, SCENE).unwrap();
            assert_eq!(explicit.programs, implicit.programs);
            assert_eq!(explicit.arrows, implicit.arrows);
        }
        for (from, to) in [
            ("class Flight", "class this.Flight"),
            ("var sun", "var this.sun"),
            ("function launch", "function this.launch"),
            ("event:MouseEvent", "this.event:MouseEvent"),
            ("Keyboard.LEFT", "this.Keyboard.LEFT"),
            ("MouseEvent.CLICK", "this.MouseEvent.CLICK"),
            ("this.launch", "this"),
            ("this.launch", "this.this.launch"),
            ("this.launch", "this.missing"),
            ("this.count++", "this.ready++"),
            ("!this.envelope.visible", "!this.sun.visible"),
            ("!this.ready", "!this.count"),
        ] {
            assert!(
                compile_controller(&script.replace(from, to), SCENE).is_err(),
                "{to}"
            );
        }
    }

    #[test]
    fn block_comments() {
        let source = include_str!("../../../examples/dispatch.vts").replace("\r\n", "\n");
        let original = compile_with_locations(&source, SCENE).unwrap();
        let body = source
            .replace("public class", "public/**/class")
            .replace(
                "event.currentTarget",
                "event/* ignored } // */.currentTarget",
            )
            .replace("clicks++;", "clicks/**/++/* ; */;");
        let text =
            format!("\u{feff}/* private function fake() {{\n 🎈 /* // */\n// /*\n{body}/**/");
        for nl in ["\n", "\r", "\r\n"] {
            let result = compile_with_locations(&text.replace('\n', nl), SCENE).unwrap();
            assert_eq!(result.bindings.programs, original.bindings.programs);
            assert_eq!(result.bindings.arrows, original.bindings.arrows);
            for id in ["envelope", "basket", "sun"] {
                assert_eq!(result.handlers[id].line, original.handlers[id].line + 3);
                assert_eq!(result.handlers[id].method, original.handlers[id].method);
            }
            let bad = format!("\u{feff}/*{nl}🎈*/ /* missing");
            assert_eq!(
                compile_with_locations(&bad, SCENE).unwrap_err(),
                "2:5: unterminated block comment"
            );
        }
        for bad in ["/*", "/*/", "/*//", "/**//*"] {
            let text = format!("{}\n  {bad}", source.trim_end());
            let col = if bad == "/**//*" { 7 } else { 3 };
            let error = compile_with_locations(&text, SCENE).unwrap_err();
            assert_eq!(
                error,
                format!(
                    "{}:{col}: unterminated block comment",
                    source.lines().count() + 1
                )
            );
        }
        let full = format!("/*{}*/{source}", "x".repeat(MAX_BYTES - source.len() - 4));
        assert!(compile_with_locations(&full, SCENE).is_ok());
        assert!(compile_with_locations(&(full + " "), SCENE).is_err());
        for bad in [
            source.replace("public", "pub/**/lic"),
            source.replace("++", "+/**/+"),
            format!("/* /* */ */{source}"),
        ] {
            assert!(compile_with_locations(&bad, SCENE).is_err());
        }
    }

    #[test]
    fn diagnostic_locations() {
        let original = "\u{feff}// λ\n// hello\n    broken";
        for source in [
            original.to_owned(),
            original.replace('\n', "\r\n"),
            original.replace('\n', "\r"),
            original.replacen('\n', "\r", 1).replace('\n', "\r\n"),
        ] {
            let error = compile_with_locations(&source, SCENE).unwrap_err();
            assert!(error.starts_with("3:5:"), "{error}");
        }
        let parser = Parser {
            methods: Default::default(),
            instances: Default::default(),
            loop_index: None,
            locals: Default::default(),
            local_slots: Default::default(),
            member_names: Default::default(),
            texts: Default::default(),
            literals: Vec::new(),
            formulas: Vec::new(),
            cursors: Default::default(),
            lengths: Default::default(),
            fractional_arrays: Default::default(),
            arrays: Default::default(),
            numbers: Default::default(),
            slots: &[],
            text: "a\r\nb\rλ🎨!",
            rest: "!",
            event: None,
            constants: HashMap::new(),
            check_marks: Default::default(),
            inputs: Default::default(),
            sliders: Default::default(),
            combo_boxes: Default::default(),
            radio_anchors: Default::default(),
            labels: Vec::new(),
            images: Vec::new(),
            sounds: Vec::new(),
            videos: Vec::new(),
            scene_groups: Vec::new(),
            buttons: Default::default(),
            counters: Default::default(),
        };
        assert_eq!(parser.error("bad"), "3:3: bad");
    }

    #[test]
    fn listener_locations() {
        let source = include_str!("../../../examples/dispatch.vts");
        let text = format!(
            "\u{feff}// private function toggleTrack(fake)\n{}",
            source
                .replace("\r\n", "\n")
                .replace("function toggleTrack(", "function\n    toggleTrack(")
        )
        .replace('\n', "\r\n");
        let located = compile_with_locations(&text, SCENE).unwrap();
        let plain = compile_controller(source, SCENE).unwrap();
        assert_eq!(located.bindings.programs, plain.programs);
        assert_eq!(located.bindings.arrows, plain.arrows);
        assert_eq!(located.handlers.len(), 3);
        assert_eq!(located.handlers["basket"], located.handlers["envelope"]);
        assert_eq!(located.handlers["basket"].method, "toggleTrack");
        assert_eq!(located.handlers["basket"].line, 17);
        assert_eq!(located.handlers["sun"].method, "home");
        assert_eq!(located.handlers["sun"].line, 22);
        for variant in [
            text.replace("\r\n", "\r"),
            text.replacen("\r\n", "\r", 4).replacen("\r\n", "\n", 6),
        ] {
            let mixed = compile_with_locations(&variant, SCENE).unwrap();
            assert_eq!(mixed.handlers, located.handlers);
        }
    }

    #[test]
    fn link_and_replace() {
        let original = compile_script(SOURCE, SCENE).unwrap();
        let changed = compile_script(
            &SOURCE.replace("envelope.toggle();", "basket.reverse();"),
            SCENE,
        )
        .unwrap();
        assert_eq!(
            original["envelope"].instructions().next(),
            Some((Op::Toggle, "envelope"))
        );
        assert_eq!(
            changed["envelope"].instructions().next(),
            Some((Op::Reverse, "basket"))
        );
        assert_eq!(original["sun"].instructions().count(), 4);
        let shared = SOURCE
            .replace(
                "public var sun:Sprite;",
                "public var sun:Sprite; public var sky:Sprite;",
            )
            .replace(
                "sun.addEventListener",
                "sky.addEventListener(MouseEvent.CLICK, returnHome); sun.addEventListener",
            );
        assert!(compile_script(&shared, SCENE.into_iter().chain([("sky", false)])).is_ok());
        let collect = SOURCE.replace("basket.toggle();", "basket.collect();");
        assert!(compile_script(&collect, SCENE).unwrap()["basket"].is_collect());
        assert!(
            compile_script(
                &SOURCE.replace("basket.toggle();", &"basket.play();".repeat(16)),
                SCENE
            )
            .is_ok()
        );
    }

    #[test]
    fn visibility_conditions() {
        let source = include_str!("../../../examples/lantern.vts");
        let scene = SCENE.into_iter().chain([("badge", false)]);
        let compile =
            |expr: &str| compile_script(&source.replace("badge.visible", expr), scene.clone());
        assert!(compile("badge.visible").is_ok());
        for bad in [
            "missing.visible",
            "badge.playing",
            "badge.visible()",
            "badge.visible == 1",
            "badge.Visible",
        ] {
            assert!(
                compile_script(&source.replacen("badge.visible", bad, 1), scene.clone()).is_err(),
                "{bad}"
            );
        }
        let single = source.replace("!envelope.visible && (badge.visible)", "badge.visible");
        assert_eq!(
            compile_script(&single, scene).unwrap()["sun"]
                .expression()
                .unwrap(),
            [Term::Visible("badge".into())]
        );
    }

    #[test]
    fn typed_visibility_tests() {
        let source = include_str!("../../../examples/eclipse.vts");
        let scene = SCENE.into_iter().chain([("badge", false)]);
        for (symbol, test) in [
            ("==", IntTest::Eq),
            ("===", IntTest::Eq),
            ("!=", IntTest::Ne),
            ("!==", IntTest::Ne),
            ("<", IntTest::Lt),
            ("<=", IntTest::Le),
            (">", IntTest::Gt),
            (">=", IntTest::Ge),
        ] {
            let text = source.replace(
                "badge.visible = true",
                &format!("event.currentTarget.visible = this.visits {symbol} -2147483648"),
            );
            let compiled = compile_script(&text, scene.clone()).unwrap();
            assert_eq!(
                compiled["envelope"].instructions().next(),
                Some((
                    Op::VisibleIf {
                        slot: 0,
                        test,
                        value: i32::MIN
                    },
                    "envelope"
                ))
            );
        }
    }

    #[test]
    fn visibility_assignment_types() {
        let source = include_str!("../../../examples/eclipse.vts");
        let scene = SCENE.into_iter().chain([("badge", false)]);
        assert!(compile_script(source, scene.clone()).is_ok());
        for stmt in [
            "missing.visible = true",
            "badge.visible = 1",
            "badge.visible = !sun.visible",
            "badge.visible = sun.visible",
            "badge.visible = visits",
            "badge.visible = sun < 1",
            "badge.visible = missing >= 1",
            "badge.visible = visits < visits",
            "badge.visible = visits == true",
            "badge.visible = visits >= 2147483648",
            "badge.visible = visits === 0 && sun.visible",
            "badge.visible = visits = 1",
            "badge.visible = visits == 0 == true",
            "missing.visible = visits > 0",
            "visits.visible = true",
            "badge.visible = !badge.playing",
            "badge.show()",
            "badge.visible()",
        ] {
            assert!(
                compile_script(&source.replace("badge.visible = true", stmt), scene.clone())
                    .is_err(),
                "{stmt}"
            );
        }
    }

    #[test]
    fn collision_terms() {
        let src = include_str!("../../../examples/docking.vts");
        let scene = [
            ("sun", false),
            ("basket", true),
            ("envelope", true),
            ("peak0", false),
            ("panel", false),
        ];
        let compile =
            |expr: &str| compile_controller(&src.replace("sun.hitTestObject(panel)", expr), scene);
        assert!(
            compile("!panel.hitTestObject(envelope) || basket.hitTestObject(sun) && sun.visible")
                .is_ok()
        );
        for invalid in [
            "sun.hitTestObject(landings)",
            "sun.hitTestObject()",
            "sun.hitTestObject(true)",
            "landings.hitTestObject(sun)",
            "sun.hitTestObject(basket, panel)",
            "sun.visible || sun.hitTestObject(ghost)",
        ] {
            assert!(compile(invalid).is_err(), "{invalid}");
        }
    }
    #[test]
    fn movement_calls() {
        let source = include_str!("../../../examples/pilot.vts");
        let scene = [
            ("envelope", true),
            ("basket", true),
            ("sun", false),
            ("badge", false),
            ("peak0", false),
        ];
        let compile =
            |s: &str| compile_controller(&source.replace("sun.moveBy(-160, 0);", s), scene);
        let valid = compile("sun.moveBy(-10000, 10000);").unwrap();
        let derived = compile("sun.moveBy(0 - (2500 * 4), 9998 + 1 * 2);").unwrap();
        assert_eq!(derived.programs, valid.programs);
        let axis = vec!["1"; 64].join("+");
        assert!(compile(&format!("sun.moveBy({axis}, {axis});")).is_ok());
        assert!(compile(&format!("sun.moveBy(0, {axis}+1);")).is_err());
        assert_eq!(
            valid.programs["sun"].instructions().last(),
            Some((
                Op::MoveBy {
                    dx: -10000,
                    dy: 10000
                },
                "sun"
            ))
        );
        for bad in [
            "sun.moveBy(10001, 0);",
            "sun.moveBy(5001 * 2, 0);",
            "sun.moveBy(0, -10000 - 1);",
            "sun.moveBy(0, 2147483647 + 1 - 2147483647);",
            "sun.moveBy(1 + true, 0);",
            "sun.moveBy(0, -10001);",
            "sun.moveBy(true, 0);",
            "sun.moveBy(1);",
            "sun.moveBy(1, 2, 3);",
            "missing.moveBy(1, 0);",
            "sun.moveBy(0.5, 1);",
            "sun.moveBy(0, 1)",
        ] {
            assert!(compile(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn arrow_bindings() {
        let source = include_str!("../../../examples/helm.vts");
        let scene = [
            ("sun", false),
            ("envelope", true),
            ("basket", true),
            ("badge", false),
        ];
        let result = compile_controller(source, scene).unwrap();
        assert_eq!(result.arrows.len(), 4);
        assert_eq!(result.arrows["sun"], "up");
        assert!(compile_script(source, scene).is_err());
        for (from, to) in [
            ("Keyboard.UP", "Keyboard.SPACE"),
            ("Keyboard.UP", "Keyboard.up"),
            ("Keyboard.UP", "MouseEvent.UP"),
            ("Keyboard.UP", "Keyboard.LEFT"),
            ("badge.bindKey", "sun.bindKey"),
            ("sun.bindKey", "missing.bindKey"),
            ("sun.bindKey", "actions.bindKey"),
            ("badge.addEventListener(MouseEvent.CLICK, dock);", ""),
        ] {
            assert!(
                compile_controller(&source.replace(from, to), scene).is_err(),
                "{from} {to}"
            );
        }
        let missing = source
            .replace(
                "public var sun:",
                "public var cloud:Sprite; public var sun:",
            )
            .replace("badge.bindKey", "cloud.bindKey");
        assert!(
            compile_controller(&missing, scene.into_iter().chain([("cloud", false)]))
                .unwrap_err()
                .contains("requires a click listener")
        );
    }
    #[test]
    fn guarded_handlers() {
        let source = include_str!("../../../examples/boarding.vts");
        let programs = compile_script(source, SCENE).unwrap();
        assert!(programs["sun"].otherwise().is_empty());
        for bad in [
            "",
            "tickets++; } else {",
            "if (tickets > 0) { tickets++; }",
            "sun.collect();",
            "ghost.pause();",
            &"tickets++;".repeat(17),
        ] {
            assert!(
                compile_script(&source.replace("tickets++;", bad), SCENE).is_err(),
                "{bad}"
            );
        }
        assert!(
            compile_script(
                &source.replace("tickets++;", &"tickets++;".repeat(16)),
                SCENE
            )
            .is_ok()
        );
    }
    #[test]
    fn field_comparisons() {
        let source = include_str!("../../../examples/tickets.vts").replace(
            "private var tickets",
            "private var cap:int = 1; private var ready:Boolean = true; private var tickets",
        );
        let compile = |expr: &str| compile_script(&source.replace("tickets == 0", expr), SCENE);
        for (op, expected) in [
            ("==", "eqfield:tickets:cap"),
            ("===", "eqfield:tickets:cap"),
            ("!=", "not eqfield:tickets:cap"),
            ("!==", "not eqfield:tickets:cap"),
            ("<", "not gefield:tickets:cap"),
            (">=", "gefield:tickets:cap"),
            ("<=", "gefield:cap:tickets"),
            (">", "not gefield:cap:tickets"),
        ] {
            let result = compile(&format!("this.tickets{op}this.cap")).unwrap();
            let terms = result["basket"]
                .expression()
                .unwrap()
                .iter()
                .cloned()
                .map(String::from)
                .collect::<Vec<_>>();
            assert_eq!(terms.join(" "), expected);
        }
        let ten = ["tickets > cap"; 10].join(" && ");
        assert_eq!(
            compile(&format!("{ten} && tickets <= cap")).unwrap()["basket"]
                .expression()
                .unwrap()
                .len(),
            31
        );
        assert!(compile(&format!("{ten} && tickets > cap")).is_err());
        for expr in [
            "tickets < ready",
            "tickets == this.sun",
            "tickets == missing",
            "tickets >= ",
            "tickets == cap == 1",
            "tickets > event.currentTarget",
        ] {
            assert!(compile(expr).is_err(), "{expr}");
        }
    }

    #[test]
    fn signed_comparisons() {
        let source = include_str!("../../../examples/tickets.vts");
        let compile = |expr: &str| compile_script(&source.replace("tickets == 0", expr), SCENE);
        let values = [i32::MIN, i32::MIN + 1, -1, 0, 1, i32::MAX - 1, i32::MAX];
        for rhs in values {
            for op in ["==", "===", "!=", "!==", "<", "<=", ">", ">="] {
                let expr = format!("tickets{op}{rhs}");
                let code = compile(&expr).unwrap();
                let terms = code["basket"].expression().unwrap();
                for lhs in values {
                    let expected = match op {
                        "==" | "===" => lhs == rhs,
                        "!=" | "!==" => lhs != rhs,
                        "<" => lhs < rhs,
                        "<=" => lhs <= rhs,
                        ">" => lhs > rhs,
                        _ => lhs >= rhs,
                    };
                    let (negate, test) = match terms {
                        [Term::Not, test] => (true, test),
                        [test] => (false, test),
                        _ => panic!("Unexpected comparison"),
                    };
                    let result = match test {
                        Term::Equal(field, n) if field == "tickets" => lhs == *n,
                        Term::AtLeast(field, n) if field == "tickets" => lhs >= *n,
                        _ => panic!("Unexpected operand"),
                    };
                    assert_eq!(result ^ negate, expected, "{lhs} {op} {rhs}");
                }
            }
        }
        for bad in [
            "tickets ! = 0",
            "tickets < = 2",
            "tickets < true",
            "tickets !== sun",
            "tickets === 2.0",
            "tickets ==== 2",
            "tickets > 1 < 4",
            "tickets < -2147483649",
            "!tickets !== 1",
            "sun.visible !== 0",
        ] {
            assert!(compile(bad).is_err(), "{bad}");
        }
        let ten = ["tickets < 2"; 10].join(" && ");
        assert!(compile(&format!("{ten} && tickets === 0")).is_ok());
        assert!(compile(&format!("{ten} && tickets !== 0")).is_err());
    }

    #[test]
    fn public_counters_are_opt_in() {
        let script = include_str!("../../../examples/tickets.vts");
        let compile = |field: &str| {
            compile_script(&script.replace("private var tickets:int = 0", field), SCENE)
        };
        assert!(!compile("private var tickets:int = 0").unwrap()["sun"].counters()[0].public);
        assert!(compile("public var tickets:int = 0").unwrap()["sun"].counters()[0].public);
        for invalid in [
            "public var tickets:int",
            "public var tickets:int = false",
            "public var tickets:Boolean = false",
            "public var tickets:int = 0; private var tickets:int = 1",
        ] {
            assert!(compile(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn private_boolean_constants() {
        let source = r#"public class Switch {
            private const OFF:Boolean = false;
            private const ON:Boolean = true;
            public var sun:Button;
            private var ready:Boolean = this.ON;
            private var points:int = 1;
            public function Switch() { sun.addEventListener(MouseEvent.CLICK, tap); }
            private function tap(e:MouseEvent):void {
                if (ready == ON && e.currentTarget.enabled !== this.OFF) {
                    sun.visible = OFF;
                    e.currentTarget.enabled = this.OFF;
                    ready = OFF;
                } else {
                    sun.visible = points >= 1;
                    sun.enabled = ON;
                    ready = this.ON;
                }
            }
        }"#;
        let literal = source
            .lines()
            .filter(|line| !line.contains("private const "))
            .collect::<Vec<_>>()
            .join("\n")
            .replace("this.", "")
            .replace("ON", "true")
            .replace("OFF", "false");
        let actual = compile_script(source, SCENE).unwrap();
        assert_eq!(actual, compile_script(&literal, SCENE).unwrap());
        assert_eq!(actual["sun"].flags().len(), 1);
        for (original, invalid) in [
            ("ON:Boolean = true", "ON:Boolean = OFF"),
            ("ON:Boolean = true", "ON:Boolean = 1"),
            ("ON:Boolean = true", "ON:int = 1"),
            ("ON:Boolean = true", "ON:String = true"),
            ("ON:Boolean = true", "OFF:Boolean = true"),
            ("e:MouseEvent", "ON:MouseEvent"),
            ("ready = OFF;", "ON = false;"),
            ("ready = OFF;", "this.OFF = !OFF;"),
            ("ready = OFF;", "ready = points;"),
            ("ready == ON", "ready == points"),
            ("ready == ON", "ready == MISSING"),
            ("points >= 1", "points >= ON"),
            ("sun.enabled = ON;", "sun.enabled = ready;"),
            ("sun.visible = OFF;", "sun.visible = ready;"),
            ("sun.visible = OFF;", "sun.moveBy(ON, 0);"),
        ] {
            assert!(
                compile_script(&source.replace(original, invalid), SCENE).is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn signed_constant_operands() {
        let source = r#"public class Board {
            private const STEP:int = 5;
            private const BACK:int = -5;
            private const LOW:int = -2147483648;
            private const ON:Boolean = true;
            public var sun:Sprite;
            public var z:int = -this.STEP;
            public function Board() { sun.addEventListener(MouseEvent.CLICK, tap); }
            private function tap(e:MouseEvent):void {
                if (z >= -STEP) {
                    z = -BACK;
                    z += -this.STEP;
                    z -= -STEP;
                    sun.moveBy(-STEP, -this.BACK);
                    sun.visible = z >= -STEP;
                }
            }
        }"#;
        let literal = source
            .replace("-this.STEP", "-5")
            .replace("-STEP", "-5")
            .replace("-this.BACK", "5")
            .replace("-BACK", "5");
        let expected = compile_script(&literal, SCENE).unwrap();
        assert_eq!(compile_script(source, SCENE).unwrap(), expected);
        assert_eq!(
            compile_script(&source.replace("-STEP", "- // sign\n STEP"), SCENE).unwrap(),
            expected
        );
        assert_eq!(
            compile_script(&source.replace("-STEP", "- /* sign */ STEP"), SCENE).unwrap(),
            expected
        );
        for bad in [
            "-LOW",
            "-this.LOW",
            "-this.z",
            "-z",
            "-sun",
            "-ON",
            "-MISSING",
            "--STEP",
            "- -STEP",
            "- -5",
            "-2147483649",
            "+STEP",
        ] {
            let input = source.replace("z = -BACK;", &format!("z = {bad};"));
            let err = compile_script(&input, SCENE).unwrap_err();
            assert!(err.starts_with("11:"), "{bad}: {err}");
            if bad.contains("LOW") {
                assert!(err.contains("exceeds int range"), "{err}");
            }
        }
        assert_eq!(
            compile_script(&source.replace("BACK:int = -5", "BACK:int = -STEP"), SCENE).unwrap(),
            expected
        );
        assert!(
            compile_script(&source.replace("BACK:int = -5", "BACK:int = -LOW"), SCENE).is_err()
        );
    }

    #[test]
    fn constant_arithmetic() {
        let source = r#"public class Board {
private const UNIT:int = 5;
private const BASE:int = this.UNIT;
private const ON:Boolean = true;
private var score:int = 1;
private const STEP:int = EXPR;
public var sun:Sprite;
public function Board() { sun.addEventListener(MouseEvent.CLICK, tap); }
private function tap(e:MouseEvent):void { score += STEP; }
}"#;
        let compile = |expr: &str| compile_script(&source.replace("EXPR", expr), SCENE);
        for (expr, literal) in [
            ("BASE", "5"),
            ("this.UNIT + BASE * 2", "15"),
            ("(this.BASE + 3) /* cell */ * 2", "16"),
            ("20 - 4 - 3", "13"),
            ("2 * -BASE - -2", "-8"),
            ("-2147483648 + 1", "-2147483647"),
            ("2147483647 * 1", "2147483647"),
            ("(1 + 2) * (3 - (4 - 5))", "12"),
        ] {
            assert_eq!(compile(expr).unwrap(), compile(literal).unwrap(), "{expr}");
        }
        for expr in [
            "STEP",
            "score",
            "this.score + 1",
            "ON",
            "false",
            "sun",
            "1 / 2",
            "1 % 2",
            "1 +",
            "()",
            "(1",
            "1)",
            "1++2",
            "1--1",
            "01",
            "2147483647 + 1 - 1",
            "-2147483648 - 1",
            "-2147483648 * -1",
            "65536 * 65536",
            "0 * 2147483648",
        ] {
            assert!(compile(expr).is_err(), "{expr}");
        }
        let e = compile("2147483647 + 1").unwrap_err();
        assert!(e.contains("6:37:") && e.contains("overflow"), "{e}");
        for n in [16, 17] {
            let expr = format!("{}1{}", "(".repeat(n), ")".repeat(n));
            assert_eq!(compile(&expr).is_ok(), n == 16);
        }
        for n in [64, 65] {
            assert_eq!(compile(&vec!["1"; n].join("+")).is_ok(), n == 64);
        }
        for replacement in ["score += STEP + 1;", "score += 2 * STEP;"] {
            assert!(
                compile_script(
                    &source
                        .replace("EXPR", "1")
                        .replace("score += STEP;", replacement),
                    SCENE
                )
                .is_err()
            );
        }
    }

    #[test]
    fn private_integer_constants() {
        let source = r#"public class Board {
            private const STEP:int = 5;
            private const LOW:int = -2147483648;
            private const HIGH:int = 2147483647;
            private const BACK:int = -5;
            public var sun:Sprite;
            private var const:int = STEP;
            public var z:int = this.LOW;
            public function Board() { sun.addEventListener(MouseEvent.CLICK, tap); }
            private function tap(e:MouseEvent):void {
                if (z <= this.HIGH && const != LOW) {
                    z = STEP;
                    const -= this.LOW;
                    z += this.STEP;
                    z += const;
                    sun.moveBy(this.STEP, BACK);
                    sun.visible = z >= STEP;
                }
            }
        }"#;
        let literal = source
            .lines()
            .filter(|line| !line.contains("private const "))
            .collect::<Vec<_>>()
            .join("\n")
            .replace("this.", "")
            .replace("STEP", "5")
            .replace("LOW", "-2147483648")
            .replace("HIGH", "2147483647")
            .replace("BACK", "-5");
        let actual = compile_script(source, SCENE).unwrap();
        assert_eq!(actual, compile_script(&literal, SCENE).unwrap());
        assert_eq!(actual["sun"].counters().len(), 2);
        let live = compile_script(&source.replace("this.STEP, BACK", "z, BACK"), SCENE).unwrap();
        assert!(
            live["sun"]
                .instructions()
                .any(|(op, _)| matches!(op, Op::Shift { .. }))
        );
        for (original, invalid) in [
            ("private const STEP", "public const STEP"),
            (
                "private const STEP:int = 5",
                "private const STEP:Boolean = true",
            ),
            ("STEP:int = 5", "STEP:int = 2147483648"),
            ("BACK:int = -5", "BACK:int = -2147483649"),
            ("BACK:int = -5", "STEP:int = -5"),
            ("STEP:int = 5", "STEP:int = BACK"),
            ("var z:int", "var STEP:int"),
            ("e:MouseEvent", "STEP:MouseEvent"),
            ("z = STEP;", "STEP = 0;"),
            ("z = STEP;", "this.STEP++;"),
            ("z = STEP;", "z = MISSING;"),
            ("z = STEP;", "z = sun;"),
            ("this.HIGH", "this.sun"),
            ("z >= STEP", "z >= const"),
            ("this.STEP, BACK", "z + 1, BACK"),
            ("this.STEP, BACK", "STEP + z, BACK"),
            ("this.STEP, BACK", "STEP, 2 * this.z"),
            ("this.STEP, BACK", "this.STEP, HIGH"),
            ("var const:int = STEP", "var const:int = z"),
        ] {
            assert!(
                compile_script(&source.replace(original, invalid), SCENE).is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn field_assignment_slots() {
        let text=include_str!("../../../examples/tickets.vts").replace("public function Tickets", "private var z:int = 4; private var a:int = 2; private var on:Boolean = true; public function Tickets");
        let compile = |stmt: &str| compile_script(&text.replace("tickets++;", stmt), SCENE);
        let map = compile("this.tickets = this.z; z -= tickets; tickets += a;").unwrap();
        let program = &map["sun"];
        assert_eq!(
            program
                .counters()
                .iter()
                .map(|c| c.name.as_str())
                .collect::<Vec<_>>(),
            ["a", "tickets", "z"]
        );
        assert_eq!(
            program.instructions().collect::<Vec<_>>(),
            [
                (Op::CopyField(2), "tickets"),
                (Op::SubField(1), "z"),
                (Op::AddField(0), "tickets")
            ]
        );
        for stmt in [
            "tickets = on;",
            "tickets += this.on;",
            "tickets -= basket;",
            "tickets = z++;",
        ] {
            assert!(compile(stmt).is_err(), "{stmt}");
        }
    }

    #[test]
    fn typed_counters() {
        let source = include_str!("../../../examples/tickets.vts");
        let compile = |a: &str, b: &str| compile_script(&source.replace(a, b), SCENE);
        assert!(compile("tickets == 0", "envelope.playing && tickets == 0").is_ok());
        assert!(compile("tickets == 0", "!(tickets >= 0)").is_ok());
        for value in ["-2147483648", "2147483647", "0", "-27"] {
            let result = compile("int = 0", &format!("int = {value}")).unwrap();
            assert_eq!(
                result["sun"].counters()[0].initial,
                value.parse::<i32>().unwrap()
            );
        }
        for value in [
            "-2147483649",
            "2147483648",
            "3.0",
            "03",
            "true",
            "",
            "+1",
            "1e1",
            "2x",
        ] {
            assert!(compile("int = 0", &format!("int = {value}")).is_err());
        }
        for expr in [
            "tickets",
            "tickets == true",
            "tickets >= 2147483648",
            "!tickets == 1",
            "tickets = = 2",
            "tickets > = 2",
            "tickets == 2 == 1",
            "tickets == 2 === true",
            "tickets.playing",
        ] {
            assert!(compile("tickets == 0", expr).is_err(), "{expr}");
        }
        for (stmt, op) in [
            ("tickets = 3", Op::SetInt(3)),
            ("tickets = 0", Op::Zero),
            ("tickets = -2147483648", Op::SetInt(i32::MIN)),
            ("tickets += 0", Op::AddInt(0)),
            ("this.tickets += 2147483647", Op::AddInt(i32::MAX)),
            ("tickets -= -2147483648", Op::AddInt(i32::MIN)),
            ("tickets -= -2", Op::AddInt(2)),
            ("tickets += tickets", Op::AddField(0)),
            ("this.tickets = tickets", Op::CopyField(0)),
            ("tickets -= this.tickets", Op::SubField(0)),
        ] {
            let program = compile("tickets++", stmt).unwrap();
            assert_eq!(
                program["sun"].instructions().collect::<Vec<_>>(),
                vec![(op, "tickets")]
            );
        }
        for stmt in [
            "tickets + +",
            "tickets = true",
            "tickets = 3.0",
            "tickets + = 3",
            "tickets -= 2147483648",
            "tickets += -2147483649",
            "tickets += 01",
            "tickets += missing",
            "tickets = this.sun",
            "tickets -= event.currentTarget",
            "tickets += tickets + 1",
            "tickets += this.tickets.playing",
            "tickets -= true",
            "tickets = 1 + 2",
            "sun += 1",
            "tickets = !tickets",
            "tickets.play()",
            "sun++",
            "++tickets",
        ] {
            assert!(compile("tickets++", stmt).is_err(), "{stmt}");
        }
        assert!(compile("event:MouseEvent", "tickets:MouseEvent").is_err());
        let fields = (0..31)
            .map(|i| format!("private var c{i}:int = 0;"))
            .collect::<String>();
        assert!(
            compile(
                "public function Tickets",
                &format!("{fields}public function Tickets")
            )
            .is_ok()
        );
        assert!(
            compile(
                "public function Tickets",
                &format!("{fields}private var extra:int = 0; public function Tickets")
            )
            .is_err()
        );
    }

    #[test]
    fn boolean_literal_comparisons() {
        let src = include_str!("../../../examples/clearance.vts");
        let compile = |expr: &str| {
            compile_script(&src.replace("if (cleared)", &format!("if ({expr})")), SCENE)
        };
        for (comparison, negated) in [
            ("== true", false),
            ("=== true", false),
            ("!= false", false),
            ("!== false", false),
            ("== false", true),
            ("=== false", true),
            ("!= true", true),
            ("!== true", true),
        ] {
            for lhs in [
                "this.cleared",
                "basket.playing",
                "event.currentTarget.visible",
                "basket.hitTestObject(sun)",
                "!cleared",
                "(cleared || envelope.playing)",
            ] {
                let reference = if negated {
                    format!("!({lhs})")
                } else {
                    lhs.into()
                };
                assert_eq!(
                    compile(&format!("{lhs} {comparison}")).unwrap(),
                    compile(&reference).unwrap()
                );
            }
        }
        assert_eq!(
            compile("cleared === true || !basket.playing == false && envelope.visible !== true")
                .unwrap(),
            compile("cleared || !!basket.playing && !envelope.visible").unwrap()
        );
        for bad in [
            "cleared == 1",
            "cleared < true",
            "cleared == true == true",
            "cleared == cleared",
            "cleared = = true",
            "cleared ==== true",
            "cleared == null",
            "cleared == false.x",
            "cleared !==",
            "true == cleared",
        ] {
            assert!(compile(bad).is_err(), "{bad}");
        }
        let full = ["cleared"; 16].join(" && ");
        assert!(compile(&format!("({full}) == true")).is_ok());
        assert!(compile(&format!("({full}) == false")).is_err());
    }

    #[test]
    fn compound_conditions() {
        let src = include_str!("../../../examples/clearance.vts");
        let compile = |expr: &str| {
            compile_script(&src.replace("if (cleared)", &format!("if ({expr})")), SCENE)
        };
        let terms = |expr: &str| {
            compile(expr).unwrap()["envelope"]
                .expression()
                .unwrap()
                .to_vec()
        };
        let flag = Term::Flag("cleared".into());
        let play = Term::Playing("basket".into());
        assert_eq!(
            terms("cleared || !basket.playing && cleared"),
            vec![
                Term::Or,
                flag.clone(),
                Term::And,
                Term::Not,
                play.clone(),
                flag.clone()
            ]
        );
        assert_eq!(
            terms("(cleared || !basket.playing) && cleared"),
            vec![Term::And, Term::Or, flag.clone(), Term::Not, play, flag]
        );
        assert_eq!(
            compile("((cleared))").unwrap()["envelope"].flag_target(),
            Some("cleared")
        );
        for bad in [
            "",
            "cleared &&",
            "!",
            "cleared & & cleared",
            "cleared | | cleared",
            "cleared &&& cleared",
            "cleared || unknown",
            "cleared || sun.playing",
            "(cleared",
            "cleared()",
            "cleared || true",
            "cleared && !envelope",
            "!cleared || 1",
        ] {
            assert!(compile(bad).is_err(), "{bad}");
        }
        for n in [12, 13] {
            assert_eq!(
                compile(&format!("{}cleared{}", "(".repeat(n), ")".repeat(n))).is_ok(),
                n == 12
            );
            assert_eq!(
                compile(&format!("{}cleared", "!".repeat(n))).is_ok(),
                n == 12
            );
        }
        for n in [16, 17] {
            assert_eq!(compile(&vec!["cleared"; n].join(" || ")).is_ok(), n == 16);
        }
    }
    #[test]
    fn boolean_fields() {
        let src = include_str!("../../../examples/clearance.vts");
        let check = |s: &str| compile_script(s, SCENE);
        let bindings = check(src).unwrap();
        assert_eq!(bindings["envelope"].flag_target(), Some("cleared"));
        assert_eq!(
            bindings["sun"].instructions().next(),
            Some((Op::Flip, "cleared"))
        );
        for (from, to) in [
            ("Boolean", "Number"),
            ("= false;", "= 0;"),
            ("= false;", "= null;"),
            ("cleared:Boolean", "sun:Boolean"),
            ("event:MouseEvent", "cleared:MouseEvent"),
            ("if (cleared)", "if (cleared.playing)"),
            ("!cleared", "!sun"),
            ("!cleared", "cleared"),
            ("cleared = true;", "sun = true;"),
            ("cleared = true;", "cleared.toggle();"),
            ("cleared = true;", "missing = true;"),
            ("cleared = true;", "cleared = 1;"),
            ("cleared = true;", "envelope.flip();"),
            ("cleared = true;", "cleared = true; basket.collect();"),
        ] {
            assert!(check(&src.replace(from, to)).is_err(), "{to}");
        }
        for count in [31, 32] {
            let extra = (0..count)
                .map(|i| format!("private var b{i}:Boolean=true;"))
                .collect::<String>();
            let text = src.replace("public function", &format!("{extra}public function"));
            assert_eq!(check(&text).is_ok(), count == 31);
        }
        assert!(super::super::compile("flip cleared").is_err());
    }
    #[test]
    fn typed_branches() {
        let source = include_str!("../../../examples/mooring.vts");
        let compile = |text: &str| compile_script(text, SCENE);
        let programs = compile(source).unwrap();
        let program = &programs["envelope"];
        assert_eq!(program.playing_target(), Some("envelope"));
        assert_eq!(program.otherwise().len(), 2);
        for (from, to) in [
            ("envelope.playing", "true"),
            ("envelope.playing", "basket.running"),
            ("envelope.playing", "missing.playing"),
            ("envelope.playing", "envelope.playing()"),
            ("basket:MovieClip", "basket:Sprite"),
            ("envelope:MovieClip", "envelope:Sprite"),
            ("else", ""),
            ("basket.pause();", "basket.collect();"),
            ("basket.play();", "basket.collect();"),
            ("envelope.play();", "unknown.play();"),
            ("envelope.pause();", "if (envelope.playing) {}"),
        ] {
            assert!(compile(&source.replace(from, to)).is_err(), "{to}");
        }
        for block in ["envelope.pause();", "envelope.play();"] {
            let empty = source
                .replace(block, "")
                .replace(&block.replace("envelope", "basket"), "");
            assert!(compile(&empty).is_err());
        }
        assert!(compile(&source.replace("basket.play();", &"basket.play();".repeat(13))).is_ok());
        assert!(compile(&source.replace("basket.play();", &"basket.play();".repeat(14))).is_err());
    }
    #[test]
    fn reject_invalid_scripts() {
        for (from, to) in [
            ("sun:Sprite", "sun:MovieClip"),
            ("sun:Sprite", "sky:Sprite"),
            ("sun:Sprite", "basket:Sprite"),
            ("basket.toggle();", "sun.play();"),
            ("basket.toggle();", "basket.stop();"),
            ("basket.toggle();", "basket.play()"),
            ("basket.toggle();", "envelope.collect();"),
            ("basket.toggle();", ""),
            ("basket.toggle();", "basket.collect(); basket.play();"),
            ("event:MouseEvent", "event:Sprite"),
            ("event:MouseEvent", "sun:MouseEvent"),
            ("sun.addEventListener", "basket.addEventListener"),
            ("CLICK", "MOVE"),
            ("returnHome);", "unknown);"),
            (
                "private function returnHome",
                "private function toggleFlight",
            ),
            ("basket.toggle();", "sky.play();"),
            (":void", ":int"),
            ("public function Flight", "public function Other"),
            ("basket.toggle();", &"basket.play();".repeat(17)),
        ] {
            let error = compile_script(&SOURCE.replace(from, to), SCENE).unwrap_err();
            assert!(error.starts_with(|c: char| c.is_ascii_digit()), "{error}");
        }
        for source in ["", "🎈", &format!("{SOURCE} ?"), &" ".repeat(MAX_BYTES + 1)] {
            assert!(compile_script(source, SCENE).is_err());
        }
        assert!(read_script(&[255_u8][..]).is_err());
        assert!(read_script(&vec![b' '; MAX_BYTES + 1][..]).is_err());
        assert!(compile_script(SOURCE, [("sun", false), ("sun", true)]).is_err());
    }
}
