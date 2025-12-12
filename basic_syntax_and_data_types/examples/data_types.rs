fn main() {
    // Scalar types
    let int_val: i32 = -42;
    let float_val: f64 = 3.14;
    let is_active: bool = true;
    let letter: char = 'R';
    println!("int: {}, float: {}, bool: {}, char: {}", int_val, float_val, is_active, letter);

    // Compound types
    let tup: (i32, f64, char) = (500, 6.4, 'z');
    let (a, b, c) = tup;
    println!("tuple: ({}, {}, {})", a, b, c);

    let arr = [1, 2, 3, 4, 5];
    println!("first array element: {}", arr[0]);
}
