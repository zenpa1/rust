#[derive(Debug)]
enum Anchor {
    FloorRune,
    PillarWard,
    SoulLantern,
}

// #[derive(Copy, Clone)] Error: the trait `Copy` cannot be implemented for this type
#[derive(Debug)]
struct Ritual {
    ritual: Anchor,
}

impl Drop for Ritual {
    fn drop(&mut self) {
        println!("Dropping Ritual containing: `{:?}`!", self.ritual);
    }
}

fn main() {
    let ritual1: Ritual = Ritual {
        ritual: Anchor::FloorRune,
    };

    let ritual2: Ritual = Ritual {
        ritual: Anchor::PillarWard,
    };

    let ritual3: Ritual = Ritual {
        ritual: Anchor::SoulLantern,
    };

    println!("Rituals created.");

    // Mid-combat timeline
    // ritual3.drop(); // explicit use of destructor method
    // allowing .drop() to occur when it use &mut self means that it literally would mutate
    // our only existing copy, so if Rust inserts its own .drop() automatically, it would be
    // a double-free, whereas drop() from std::mem::drop simply takes ownership of the value
    // and does nothing with it, ending with its destruction/consumption
    drop(ritual3);
    println!("Adventurer strikes the boss!");
    // println!("{:?}", ritual3); // borrow of moved value (already dropped!)
}
