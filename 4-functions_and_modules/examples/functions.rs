fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    greet("Rustacean");
    let sum = add(2, 3);
    println!("Sum: {}", sum);
}
