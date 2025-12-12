# Collections and Error Handling

This chapter covers Rust's standard collections (vectors, strings, hash maps) and how to handle errors using `Option` and `Result` types.

## Vectors
- Vectors (`Vec<T>`) are growable arrays.

> **Note:** You cannot push to a vector unless it is mutable. The `push` method requires a mutable reference.

**Example:**
```rust
let mut v = vec![1, 2, 3];
v.push(4); // OK

let v2 = vec![1, 2, 3];
v2.push(4); // ERROR: cannot borrow as mutable
```
println!("{:?}", v);

## Strings
  ```rust
  let mut s = String::from("hello");
  s.push_str(" world");
  println!("{}", s);
  ```
> **Note:**
> - `let s = "toto";` creates a string literal of type `&'static str` (a reference to a fixed string in the program's binary).
> - `let s = String::from("toto");` creates a `String` (an owned, growable string allocated on the heap).
> - Use `String` when you need to modify or own the string data.

**Example:**
```rust
let mut s = String::from("hello");
s.push_str(" world");
println!("{}", s);
```

## Hash Maps
- `HashMap<K, V>` stores key-value pairs.

> **Note:** Rust does not have a built-in short literal notation for HashMaps like Python or JavaScript. You must use `HashMap::new()` and `insert`, or use `collect` with an iterator.

**Example:**
```rust
use std::collections::HashMap;
let mut scores = HashMap::new();
scores.insert("Blue", 10);
scores.insert("Red", 50);
println!("{:?}", scores);

// Or using collect:
let map: HashMap<&str, i32> = [("a", 1), ("b", 2)].iter().cloned().collect();
println!("{:?}", map);
```

For more concise initialization, you can use the `maplit` crate's `hashmap!` macro:
```rust
use maplit::hashmap;

let map = hashmap! {
    "a" => 1,
    "b" => 2,
};
println!("{:?}", map);
```
This requires adding `maplit` as a dependency in your `Cargo.toml`.

## Option and Result Types
- `Option<T>` is used for values that may or may not be present.
- `Result<T, E>` is used for error handling.

> **Note:** Both `Option` and `Result` have an `unwrap()` method. Calling `unwrap()` on `Some` or `Ok` returns the value inside. If you call `unwrap()` on `None` or `Err`, your program will panic (crash). For safer code, use `unwrap_or(default)`, `unwrap_or_else`, or pattern matching to handle all cases.

**Example:**
```rust
fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

fn safe_divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

let result = divide(10.0, 2.0);
println!("10 / 2 = {}", result.unwrap()); // panics if result is None
println!("10 / 0 = {}", divide(10.0, 0.0).unwrap_or(0.0)); // prints 0.0 if None
```

---

**Next:** Traits and generics in Rust.