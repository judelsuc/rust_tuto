fn main() {
    let s = String::from("hello");
    let t = s; // s is moved to t
    // println!("{}", s); // error: s is no longer valid
    println!("{}", t);
}
