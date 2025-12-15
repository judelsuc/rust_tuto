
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

### String Formatting
Rust uses curly braces `{}` as placeholders in format strings. You can insert values into strings using `println!`, `format!`, or `eprintln!`:

```rust
let name = "Alice";
let age = 30;
println!("My name is {} and I am {} years old.", name, age);
```

You can also use named arguments:
```rust
println!("{name} is {age} years old.", name = name, age = age);
```

For debug output, use `{:?}`:
```rust
let numbers = vec![1, 2, 3];
println!("Numbers: {:?}", numbers);
```
### Formatting Floats and Numbers
You can control the formatting of numbers, including floats and integers, using format specifiers similar to printf:

- **Floats:**
  ```rust
  let pi = 3.14159;
  println!("{:.2}", pi); // prints 3.14
  println!("{:8.3}", pi); // width 8, 3 decimals: '   3.142'
  ```
- **Hexadecimal, Octal, Binary:**
  ```rust
  let n = 255;
  println!("{:x}", n); // hexadecimal: ff
  println!("{:X}", n); // uppercase hex: FF
  println!("{:o}", n); // octal: 377
  println!("{:b}", n); // binary: 11111111
  ```
You can combine these with other formatting options for more control over output.

---

**Next:** Control flow in Rust.