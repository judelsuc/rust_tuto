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
- Example:
  ```rust
  fn add(a: i32, b: i32) -> i32 {
      a + b
  }

  fn main() {
      let sum = add(2, 3);
      println!("Sum: {}", sum);
  }
  ```

## Organizing Code with Modules
- Use `mod` to declare modules and organize code into files.
- Example:
  ```rust
  // main.rs
  mod math;

  fn main() {
      println!("2 + 3 = {}", math::add(2, 3));
  }

  // math.rs
  pub fn add(a: i32, b: i32) -> i32 {
      a + b
  }
  ```

---

**Next:** Ownership, borrowing, and lifetimes in Rust.