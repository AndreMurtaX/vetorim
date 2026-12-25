use vetorim_bytecode::{Instruction, Op};
pub trait Host {
    fn running(&self, id: &str) -> bool;
    fn set_running(&mut self, id: &str, running: bool);
    fn reset(&mut self, id: &str);
}
pub fn execute(host: &mut impl Host, i: &Instruction) {
    let id = &i.target;
    match i.op {
        Op::Reset => host.reset(id),
        Op::Play => host.set_running(id, true),
        Op::Pause => host.set_running(id, false),
        Op::Toggle => host.set_running(id, !host.running(id)),
    }
}
