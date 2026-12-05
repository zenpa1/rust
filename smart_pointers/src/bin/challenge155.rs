use std::cell::RefCell;
use std::rc::Rc;

struct SoulPool {
    vit: u32,
    max_vit: u32,
}

impl SoulPool {
    fn damage(&mut self, amt: u32) {}

    fn heal(&mut self, amt: u32) {}
}

trait PartyMember {
    fn act(&self, val: u32);
}

struct Vanguard {
    name: String,
    pool: Rc<RefCell<SoulPool>>, // shared vit pool
    retribution: RefCell<u32>,   // private hit counter
}

struct Cleric {
    name: String,
    pool: Rc<RefCell<SoulPool>>, // shared vit pool
}

struct Arcanist {
    name: String,
    pool: Rc<RefCell<SoulPool>>, // shared vit pool
}

fn main() {}
