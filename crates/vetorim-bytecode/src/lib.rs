use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase", try_from = "String")]
pub enum Op {
    Play,
    Pause,
    Toggle,
    Reset,
    Reverse,
    Collect,
}
impl TryFrom<String> for Op {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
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
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Instruction {
    pub op: Op,
    pub target: String,
}

/// Legacy code objects keep their first instruction at the top level.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct EncodedProgram {
    op: Op,
    target: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    then: Vec<Instruction>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(try_from = "EncodedProgram")]
pub struct Program(EncodedProgram);
impl Program {
    pub const LIMIT: usize = 16;
    pub fn new(first: Instruction, then: Vec<Instruction>) -> Result<Self, String> {
        EncodedProgram {
            op: first.op,
            target: first.target,
            then,
        }
        .try_into()
    }
    pub fn instructions(&self) -> impl Iterator<Item = (Op, &str)> {
        std::iter::once((self.0.op, self.0.target.as_str()))
            .chain(self.0.then.iter().map(|i| (i.op, i.target.as_str())))
    }
    pub fn is_collect(&self) -> bool {
        self.0.op == Op::Collect
    }
}
impl TryFrom<EncodedProgram> for Program {
    type Error = String;
    fn try_from(value: EncodedProgram) -> Result<Self, String> {
        if value.then.len() >= Self::LIMIT {
            return Err("maximum 16 instructions per click".into());
        }
        let p = Self(value);
        if !p.0.then.is_empty() && p.instructions().any(|(op, _)| op == Op::Collect) {
            return Err("collect must be the only instruction".into());
        }
        Ok(p)
    }
}
