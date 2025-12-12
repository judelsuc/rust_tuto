
# Functions and Modules

In this chapter, you'll learn how to define and use functions, pass parameters, return values, and organize code with modules.

## Defining and Calling Functions
- Functions are defined with the `fn` keyword.
- Example:
  ```rust
  fn greet(name: &str) {
      println!("Hello, {}!", name);
  }

  fn main() {
      greet("Rustacean");
  }
  ```


## Function Parameters and Return Values
- Specify parameter types and return types.

### How return works in Rust
- Rust functions return the value of the last expression automatically, without needing the `return` keyword.
- If you use a semicolon at the end of the last line, it becomes a statement and does not return a value.
- You can also use the `return` keyword to return early or explicitly.

**Examples:**
```rust
fn add(a: i32, b: i32) -> i32 {
  a + b // implicit return (no semicolon)
}

fn double(x: i32) -> i32 {
  return x * 2; // explicit return
}

fn nothing() {
  // returns the unit type () implicitly
}
```

fn main() {
  let sum = add(2, 3);
  println!("Sum: {}", sum);
}

## Organizing Code with Modules
- Use `mod` to declare modules and organize code into files.
- You can use the `use` keyword to bring items from a module into scope, so you don't need to use the module prefix every time.

**Example:**
```rust
// main.rs
mod math;
use math::add; // now you can call add() directly

fn main() {
  println!("2 + 3 = {}", add(2, 3));
}

// math.rs
pub fn add(a: i32, b: i32) -> i32 {
  a + b
}
```

## Function Pointers in Rust
Rust supports function pointers, which let you store and pass functions as values. The type for a function pointer is written as `fn(param_types) -> return_type`.

**Example:**
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let f: fn(i32, i32) -> i32 = add;
    let result = f(2, 3);
    println!("Result: {}", result);
}
```
You can pass function pointers to other functions, store them in variables, and use them like in C, but with Rust's safety guarantees.

> **Note:** In Rust, the exclamation mark `!` at the end of `println!` (and similar macros like `format!`, `vec!`, etc.) indicates that it is a macro, not a regular function. Macros can take variable numbers of arguments and perform code generation at compile time.


## Macros in Rust
Macros are a powerful feature in Rust that allow you to write code that writes other code (metaprogramming). Macros can take a variable number of arguments and generate code at compile time.

- Macros are invoked with a `!` at the end of their name, e.g., `println!`, `vec!`, `format!`.
- They are used for tasks like code generation, conditional compilation, and more.

**Examples:**
```rust
println!("Hello, {}!", name); // prints formatted text
let v = vec![1, 2, 3]; // creates a vector
```

Macros are different from functions: they operate on the code itself before it is compiled, allowing for more flexibility and power, but also requiring more care.

## Defining Your Own Macros
You can define your own macros in Rust using the `macro_rules!` keyword. Macros allow you to write code that generates other code at compile time.

**Example:**
```rust
macro_rules! say_hello {
  () => {
    println!("Hello from a macro!");
  };
}

fn main() {
  say_hello!();
}
```

This macro, when invoked with `say_hello!()`, expands to a `println!` statement. Macros can be much more complex, taking arguments and matching patterns, but this is the basic syntax.

---

**Next:** Ownership, borrowing, and lifetimes in Rust.

