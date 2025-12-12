fn main() {
    let mut s = String::from("hello");
    let r1 = &s; // immutable borrow
    let r2 = &s; // another immutable borrow
    println!("{} {}", r1, r2);
    // let r3 = &mut s; // error: cannot borrow as mutable while immutable borrows exist
}
