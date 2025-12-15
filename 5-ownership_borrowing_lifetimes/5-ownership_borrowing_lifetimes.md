# Ownership, Borrowing, and Lifetimes

This chapter introduces Rust's unique ownership system, borrowing rules, and lifetimes, which are key to safe memory management.

## Ownership
- Every value in Rust has a single owner (variable).
- When the owner goes out of scope, the value is dropped (memory is freed).
- Assignment or passing a value moves ownership unless the type implements `Copy`.
- Example:
  ```rust
  let s = String::from("hello");
  let t = s; // s is moved to t, s is no longer valid
  // println!("{}", s); // error!
  ```

## Borrowing and References
- You can borrow a value using references (`&T` for immutable, `&mut T` for mutable).
- Multiple immutable references allowed, only one mutable reference at a time.

### How to Share a Mutable Reference (`r3`)
Rust enforces that you cannot have a mutable reference (`&mut T`) while immutable references (`&T`) are still in use. To create a mutable reference, all immutable references must go out of scope (i.e., not be used after their last usage).

**Example:**
```rust
let mut s = String::from("hello");
{
    let r1 = &s; // immutable borrow
    let r2 = &s; // another immutable borrow
    println!("{} {}", r1, r2); // r1 and r2 are used here
} // r1 and r2 go out of scope here
let r3 = &mut s; // now allowed: no active immutable borrows
println!("{}", r3);
```
By ensuring all immutable borrows are finished (out of scope), you can then create and use a mutable reference.

## Slices
- Slices let you reference a part of a collection without taking ownership.
- Example:
  ```rust
  let arr = [1, 2, 3, 4];
  let slice = &arr[1..3]; // slice of arr[1] and arr[2]
  println!("{:?}", slice);
  ```


## Lifetimes (Basic Overview)
- Lifetimes ensure references are always valid.
- Most lifetimes are inferred, but sometimes you must annotate them.

**Example:**
```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
  if x.len() > y.len() { x } else { y }
}
```
**Example usage:**
```rust
fn main() {
  let s1 = String::from("long string");
  let s2 = String::from("short");
  let result = longest(&s1, &s2);
  println!("Longest: {}", result);
}
```


**Counter-example: What if the lifetime is not specified?**
If you omit the lifetime annotation, Rust cannot guarantee the returned reference is valid, and you will get a compiler error:

```rust
// This will NOT compile:
fn longest(x: &str, y: &str) -> &str {
  if x.len() > y.len() { x } else { y }
}
```
The error will be similar to:
> error[E0106]: missing lifetime specifier
> help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from


### What is the `'` character for in lifetimes?
In Rust, the `'` character is used to introduce a named lifetime parameter. For example, `'a` is a name for a specific lifetime. It does not mean a character or a string, but rather a label for how long a reference is valid. Lifetime parameters help the compiler ensure references do not outlive the data they point to, preventing dangling references and memory safety bugs.

You will see lifetimes written as `<'a>`, `&'a T`, etc., where `'a` is just a name (it could be any valid identifier, but `'a`, `'b`, etc. are conventional).

Rust requires explicit lifetimes in this case to prevent returning a reference that could become invalid (dangling reference).

---

**Next:** Structs and enums in Rust.