use vetorim_bytecode::{Instruction, Op};
pub fn compile(source: &str) -> Result<Instruction, String> {
    let mut words = source.split_whitespace();
    let op = match words.next() {
        Some("play") => Op::Play,
        Some("pause") => Op::Pause,
        Some("reset") => Op::Reset,
        Some("toggle") => Op::Toggle,
        _ => return Err("esperado play, pause, toggle ou reset".into()),
    };
    let target = words.next().ok_or("faltou o identificador de destino")?;
    if words.next().is_some() {
        return Err("use apenas uma ação e um destino por clique".into());
    }
    Ok(Instruction {
        op,
        target: target.into(),
    })
}
#[test]
fn invalid() {
    for s in ["", "go a", "play", "pause a b"] {
        assert!(compile(s).is_err())
    }
}
