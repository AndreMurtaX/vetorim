use std::collections::HashMap;
use vetorim_core::Id;
#[derive(Default)]
pub struct Palette(HashMap<Id, u32>);
impl Palette {
    pub fn insert(&mut self, id: Id, rgb: u32) {
        self.0.insert(id, rgb);
    }
    pub fn color(&self, id: &str) -> u32 {
        self.0[id]
    }
}
