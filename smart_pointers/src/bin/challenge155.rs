use std::cell::RefCell;
use std::rc::Rc;

struct SoulPool {
    vit: u32,
    max_vit: u32,
}

impl SoulPool {
    fn new() -> SoulPool {
        SoulPool {
            vit: 50,
            max_vit: 100,
        }
    }

    fn damage(&mut self, amt: u32) {
        // Clamps to 0 for u32
        // max(limit) - never go below
        self.vit = self.vit.saturating_sub(amt);
    }

    fn heal(&mut self, amt: u32) {
        // Clamps to max of u32 w/ max_vit (by minimum of the two values)
        // min(limit) - never go above
        self.vit = self.vit.saturating_add(amt).min(self.max_vit);
    }
}

enum Action {
    TankDmg(u32),
    HealDmg(u32),
    Inspect,
}

trait PartyMember {
    fn act(&self, action: Action);
}

struct Vanguard {
    name: String,
    pool: Rc<RefCell<SoulPool>>, // shared vit pool
    retribution: RefCell<u32>,   // private hit counter
}

impl PartyMember for Vanguard {
    // fn act(&self, action: Action) {
    //     if let Action::TankDmg(val) = action {
    //         self.pool.borrow_mut().damage(val);
    //     }
    //     println!("Current vit after dmg is: {}", self.pool.borrow().vit);
    // }

    fn act(&self, action: Action) {
        match action {
            Action::TankDmg(val) => {
                self.pool.borrow_mut().damage(val);
                println!("Current vit after dmg is: {}", self.pool.borrow().vit);
                *self.retribution.borrow_mut() += 1; // deref the returned RefMut
                println!("Since Vanguard was used, retribution count = {}", self.retribution.borrow());
            }
            _ => {}
        }
    }
}

struct Cleric {
    name: String,
    pool: Rc<RefCell<SoulPool>>, // shared vit pool
}

impl PartyMember for Cleric {
    fn act(&self, action: Action) {
        match action {
            Action::HealDmg(val) => {
                self.pool.borrow_mut().heal(val);
                println!("Current vit after heal is: {}", self.pool.borrow().vit);
            }
            _ => {}
        }
    }
}

struct Arcanist {
    name: String,
    pool: Rc<RefCell<SoulPool>>, // shared vit pool
}

impl PartyMember for Arcanist {
    fn act(&self, action: Action) { // is _val inevitable here?
        match action {
            Action::Inspect => {
                println!("The Arcanist reads the current soul pool: {}", self.pool.borrow().vit);
            }
            _ => {}
        }
    }
}

fn main() {
    // Shared soul pool for everyone to clone (start at 50 vit)
    let sp = Rc::new(RefCell::new(SoulPool::new()));

    // pool = Rc -> RefCell -> SoulPool
    let vanguard = Vanguard { 
        name: String::from("Gridlock"),
        pool: Rc::clone(&sp),
        retribution: RefCell::new(0),
    };

    let cleric = Cleric {
        name: String::from("Anya"),
        pool: Rc::clone(&sp),
    };

    let arcanist = Arcanist {
        name: String::from("Vilen"),
        pool: Rc::clone(&sp),
    };

    // 50 - 20 = 30
    vanguard.act(Action::TankDmg(20));

    // 30 + 100 = 130 -> 100 (clamp)
    cleric.act(Action::HealDmg(20));

    // Read
    arcanist.act(Action::Inspect);

    println!("{} co-owners detected.", Rc::strong_count(&sp));
}
