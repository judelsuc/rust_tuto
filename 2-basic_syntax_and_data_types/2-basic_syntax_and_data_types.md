# Basic Syntax and Data Types

In this chapter, you'll learn about Rust's basic syntax, variables, mutability, and the main data types.

## Variables and Mutability

### What does "immutable" mean?
In Rust, variables are **immutable** by default. This means that once a value is assigned to a variable, it cannot be changed unless you explicitly make it mutable using the `mut` keyword.

**Immutability in Rust:**
- Example:
  ```rust
  let x = 5; // immutable, cannot be changed
  // x = 6; // This would cause a compile error
  let mut y = 10; // mutable, can be changed
  y = 15; // OK
  ```

### Difference with a C constant
- In C, a `const` variable is a compile-time constant; its value must be known at compile time and cannot be changed or reassigned.
- In Rust, an immutable variable (without `mut`) cannot be changed after assignment, but its value can be computed at runtime. If you want a true compile-time constant in Rust, use the `const` keyword:
  ```rust
  const MAX_POINTS: u32 = 100;
  ```
- So, Rust's `let` (immutable) is like a normal variable that can't be reassigned, while `const` in Rust is closer to C's `const`.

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
## Difference Between Tuples and Arrays
**Tuples:**
- Can contain elements of different types (e.g., `(i32, f64, char)`).
- Each position in the tuple can have a different type.
- Access elements by position (e.g., `tup.0`, `tup.1`).

**Arrays:**
- All elements must have the same type (e.g., `[i32; 5]`).
- Fixed length, known at compile time.
- Access elements by index (e.g., `arr[0]`).

## Inserting into Tuples and Arrays
Unlike vectors, you cannot insert new elements into tuples or arrays after they are created. Both tuples and arrays have a fixed size:
- **Tuples:** The number and types of elements are fixed at creation. You cannot add or remove elements.
- **Arrays:** The length is fixed at creation. You cannot push or insert new elements.

If you need a growable collection, use a `Vec<T>` (vector) instead.

## Basic Input/Output
- Use `println!` for output.
- For input, use the `std::io` module (see examples).

---

**Next:** Control flow in Rust.