fn main() {
    let x = 5;
    let y = &x;
    let z = Box::new(x);

    assert_eq!(5, x);
    // assert_eq!(5, y); // cannot cmp int with ref to int
    assert_eq!(5, *y);
    // assert_eq!(5, z); // cannot cmp int with box pointing to duplicated int
    assert_eq!(5, *z);
}
