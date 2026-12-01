#[derive(Debug)]
enum Anchor {
    FloorRune,
    PillarWard,
    SoulLantern,
}

// #[derive(Copy, Clone)] Error: the trait `Copy` cannot be implemented for this type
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
}
