use std::rc::Rc;
use std::cell::RefCell;

fn main() {
    let x = 5;
    let y = &x;
    let z = Box::new(x);

    assert_eq!(5, x);
    // assert_eq!(5, y); // cannot cmp int with ref to int
    assert_eq!(5, *y);
    // assert_eq!(5, z); // cannot cmp int with box pointing to duplicated int
    assert_eq!(5, *z);

    // imagine value was a node in a graph with multiple edges
    let value = Rc::new(RefCell::new(5));
    let a = Rc::clone(&value);
    let b = Rc::clone(&value);

    // what if I mutate said node?
    *value.borrow_mut() *= 10;

    println!("{a:?} and {b:?} are the same");

    let dupe = Rc::new(420);
    let c = Rc::clone(&dupe);
    let d = Rc::clone(&dupe);
    println!("{c} and {d} are the same");
}
