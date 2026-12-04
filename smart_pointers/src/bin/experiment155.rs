#[derive(Debug)]
enum List {
    Cons(Rc<RefCell<i32>>, Rc<List>),
    Nil,
}

use crate::List::{Cons, Nil};
use std::cell::RefCell;
use std::rc::Rc;

trait Inspectable {
    // Inspecting a target requires no mutable reference yet a dummy needs
    // to record how many times it was inspected
    fn inspect(&self);
}

struct TrainingDummy {
    name: String,
    inspect_count: RefCell<u32>, // single owner, runtime-checked mutability
}

impl Inspectable for TrainingDummy {
    fn inspect(&self) {
        // Dynamically check out exclusive write access
        let mut count = self.inspect_count.borrow_mut();
        *count += 1;
        println!("{} inspected! Total inspections: {}", self.name, *count);
    } // `count` (RefMut<u32>) drops right here at `}`, unlocking the RefCell
}

struct Adventurer {
    name: String,
    pouch: Rc<RefCell<u32>>, // shared ownership + interior mutability
}

fn main() {
    // let value = Rc::new(RefCell::new(5)); // Rc points to a RefCell<i32> with payload: 5
    // let a = Rc::new(Cons(Rc::clone(&value), Rc::new(Nil)));

    // let b = Cons(Rc::new(RefCell::new(3)), Rc::clone(&a));
    // let c = Cons(Rc::new(RefCell::new(4)), Rc::clone(&a));

    // *value.borrow_mut() += 10;

    // println!("a after = {a:?}");
    // println!("b after = {b:?}");
    // println!("c after = {c:?}");

    let dummy = TrainingDummy {
        name: String::from("Straw Knight"),
        inspect_count: RefCell::new(0),
    };

    dummy.inspect();
    dummy.inspect();

    let shared_gold = Rc::new(RefCell::new(100));

    let warrior = Adventurer {
        name: String::from("Kael"),
        pouch: Rc::clone(&shared_gold),
    };

    let mage = Adventurer {
        name: String::from("Lyra"),
        pouch: Rc::clone(&shared_gold),
    };

    // Warrior loots 50 gold (locks, mutates, and immediately unlocks at `;`)
    println!("Warrior loots 50 gold and inserts it into the shared pouch.");
    *warrior.pouch.borrow_mut() += 50;

    /*
    Non-Lexical Lifetimes (NLL) only apply to plain references (&T and &mut T),
    never to owned types that implement Drop, so if you want to do it this way,
    put 'warrior_lock' in its own { ... } block or call 'drop(warrior_lock)'
    */
    // let mut warrior_lock = warrior.pouch.borrow_mut(); // Lock is HELD (`borrow_state = -1`)
    // *warrior_lock += 50;

    // // CRASH! `warrior_lock` hasn't dropped yet, so the bouncer panics:
    // // "already borrowed: BorrowMutError"
    // let mut mage_lock = mage.pouch.borrow_mut();

    println!("{} sees: {}g", warrior.name, warrior.pouch.borrow());
    println!("{} sees: {}g", mage.name, mage.pouch.borrow());

    // Mage spends 30 gold (locks, mutates, and immediately unlocks at `;`)
    println!("Mage spends 30 gold from the shared pouch.");
    // *mage.pouch.borrow_mut() -= 30;

    println!("{} sees: {}g", warrior.name, warrior.pouch.borrow());
    println!("{} sees: {}g", mage.name, mage.pouch.borrow());
}
