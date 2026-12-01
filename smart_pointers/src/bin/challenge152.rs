use std::ops::{Deref, DerefMut};

#[derive(Debug)]
struct Ward<T> {
    value: T,
}

impl<T> Ward<T> {
    // Constructor method
    fn new(value: T) -> Ward<T> {
        Ward { value }
    }
}

// Q: Why do we need to impl this before DerefMut?
// A: DerefMut is declared with a supertrait bound (Deref is a prerequisite)
//    A smart pointer with exclusive write access must guarantee read access
impl<T> Deref for Ward<T> {
    // Q: Why is this not found in DerefMut's impl?
    // A: DerefMut inherits type Target directly from Deref
    type Target = T;
    
    // Borrows self and returns an IMMUTABLE REFERENCE to the inner value
    fn deref(&self) -> &Self::Target {
        println!("Ward::deref triggered");
        &self.value
    }
}

impl<T> DerefMut for Ward<T> {
    // Borrows self and returns a MUTABLE REFERENCE to the inner value
    fn deref_mut(&mut self) -> &mut Self::Target {
        println!("Ward::mutderef triggered");
        &mut self.value
    }
}

fn main() {
    // let mut comparison_source: Ward<char> = Ward { value: 'a' };
    // *comparison_source = 'b';
    // assert_eq!(comparison_source.value, 'b');

    // let comparison_target: Ward<char> = Ward { value: 'b' };
    // assert_eq!(comparison_source.value, comparison_target.value);

    // // We can still use them afterward, meaning we did not move anything
    // println!("src: {:?}", comparison_source);
    // println!("tgt: {:?}", comparison_target);
    // println!("src: {:?}", comparison_source);
    // println!("tgt: {:?}", comparison_target);

    // Non-destructive inspection
    let container1: Ward<String> = Ward::new(String::from("John Bar"));
    println!("{}", *container1); // access
    assert_eq!("John Bar", *container1); // compare

    // Chained coercion on lore reads
    let container2: Ward<String> = Ward::new(String::from("John Goon"));
    shrine_offer(&container2);

    // Exclusive tempering & safe downgrades
    let mut container3: Ward<String> = Ward::new(String::from("John Gonk"));
    blacksmith_modify(&mut container3);
    println!("{}", *container3);

    // Deref hopping (1 mut downgrade and 2 Deref hops)
    // &mut Ward<String> -> &Ward<String> -> &String -> &str
    shrine_offer(&mut container3);

    // Ward escalation check
    // This will break if allowed because if we have multiple immutable references,
    // then according to borrow checker rules, if may result in data races
    // blacksmith_modify(&container2); // expected mutable reference, found immutable
}

fn shrine_offer(offering: &str) {
    println!("{}", offering);
}

fn blacksmith_modify(item: &mut String) {
    item.push_str(" much better");
}