# Basic Syntax and Data Types

In this chapter, you'll learn about Rust's basic syntax, variables, mutability, and the main data types.

## Variables and Mutability
- Variables are immutable by default. Use `mut` to make them mutable.
- Example:
  ```rust
  let x = 5; // immutable
  let mut y = 10; // mutable
  y = 15;
  ```

## Scalar Types
- **Integers**: `i32`, `u32`, `i64`, etc.
- **Floats**: `f32`, `f64`
- **Booleans**: `bool`
- **Characters**: `char`

## Compound Types
- **Tuples**: Fixed-size, can contain different types.
  ```rust
  let tup: (i32, f64, char) = (500, 6.4, 'z');
  let (a, b, c) = tup;
  ```
- **Arrays**: Fixed-size, same type.
  ```rust
  let arr = [1, 2, 3, 4, 5];
  let first = arr[0];
  ```

## Basic Input/Output
- Use `println!` for output.
- For input, use the `std::io` module (see examples).

---

**Next:** Control flow in Rust.