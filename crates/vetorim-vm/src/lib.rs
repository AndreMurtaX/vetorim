use vetorim_bytecode::{Op, Program};
pub fn is_collect(i: &Program) -> bool {
    i.is_collect()
}
pub trait Host {
    fn running(&self, id: &str) -> bool;
    fn set_running(&mut self, id: &str, running: bool);
    fn collect(&mut self, id: &str);
    fn reverse(&mut self, id: &str);
    fn reset(&mut self, id: &str);
}
pub fn execute(host: &mut impl Host, i: &Program) {
    for (op, id) in i.instructions() {
        match op {
            Op::Collect => host.collect(id),
            Op::Reverse => host.reverse(id),
            Op::Reset => host.reset(id),
            Op::Play => host.set_running(id, true),
            Op::Pause => host.set_running(id, false),
            Op::Toggle => host.set_running(id, !host.running(id)),
        }
    }
}
