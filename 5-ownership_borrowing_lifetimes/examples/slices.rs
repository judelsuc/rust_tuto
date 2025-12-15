fn main() {
    let arr = [1, 2, 3, 4];
    let slice = &arr[1..3];
    println!("Array slice: {:?}", slice);

    // String slice example
    let s = String::from("hello world");
    let hello = &s[0..5];
    let world = &s[6..];
    println!("String slice 1: {}", hello);
    println!("String slice 2: {}", world);
}
