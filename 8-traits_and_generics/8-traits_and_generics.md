
# Traits and Generics

This chapter covers how to define and use traits and generics in Rust, enabling code reuse and abstraction.


## Traits
- Traits are like interfaces: they define shared behavior.

- Example:
  ```rust
  trait Greet {
      fn greet(&self);
  }

  struct Person {
      name: String,
  }

  impl Greet for Person {
      fn greet(&self) {
          println!("Hello, my name is {}!", self.name);
      }
  }
  ```
### Traits, Modules, and Visibility

Traits and their implementations are subject to Rust's module system and visibility rules. By default, traits and their methods are private to the module in which they are defined. To use a trait or call its methods from other modules, you must declare the trait (and any relevant methods or types) as `pub` (public).

**Example:**
```rust
// In library.rs
pub trait Describe {
    fn describe(&self) -> String;
}

pub struct Book {
    pub title: String,
    pub author: String,
    pub pages: u32,
}

impl Describe for Book {
    fn describe(&self) -> String {
        format!("{} by {}, {} pages", self.title, self.author, self.pages)
    }
}

impl Book {
    pub fn describe(&self) -> String {
        <Book as Describe>::describe(self)
    }
}
```

To use `Book` and its `describe()` method from another module (e.g., `main.rs`), both the trait and the method must be public. Otherwise, you will get a visibility or method-not-found error.

- Example usage in `main.rs`:
  ```rust
  mod library;
  use library::Book;

  fn main() {
      let book = Book { /* ... */ };
      println!("{}", book.describe());
  }
  ```

- If the trait or method is not public, you will see errors like:
  `error[E0599]: no method named 'describe' found for struct 'Book' in the current scope`

---

## Generics
- Generics allow you to write code that works with any type.

> **Note:** In the example below, `T: PartialOrd` is a trait bound. `PartialOrd` is a standard trait that allows types to be compared using `<`, `>`, `<=`, and `>=`. Only types that implement `PartialOrd` can be used with this function. Most primitive types (like numbers and strings) implement `PartialOrd`.

**Example:**
```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    largest
}
```
## Common Standard Traits
Here are some of the most common standard traits in Rust:
- `Copy` and `Clone`: For types that can be duplicated.
- `Debug`: For formatting with `{:?}`.
- `Display`: For user-facing formatting with `{}`.
- `PartialEq` and `Eq`: For equality comparisons (`==`, `!=`).
- `PartialOrd` and `Ord`: For ordering comparisons (`<`, `>`, `<=`, `>=`).
- `Default`: For types that have a sensible default value.
- `Drop`: For custom cleanup when a value goes out of scope.
- `Iterator`: For types that can be iterated over in a `for` loop.
- `From` and `Into`: For value conversions.
- `AsRef` and `AsMut`: For cheap reference conversions.

These traits are widely used in the standard library and in generic programming.

## Traits with Generics
- You can use traits as bounds on generics to require certain behavior.
- Example:
  ```rust
  fn print_greeting<T: Greet>(item: &T) {
      item.greet();
  }
  ```

---

**Next:** Mini-project and next steps.