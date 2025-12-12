

# Structs and Enums

This chapter covers how to define and use structs and enums in Rust, including methods and pattern matching.

## Structs
- Structs are custom data types that let you group related values.
- Example:
  ```rust
  struct Person {
      name: String,
      age: u8,
  }

  fn main() {
      let alice = Person { name: String::from("Alice"), age: 30 };
      println!("{} is {} years old", alice.name, alice.age);
  }
  ```


## Methods and Associated Functions
- Methods are functions defined within a struct's `impl` block.
- Example:
  ```rust
  struct Person {
      name: String,
      age: u8,
  }

  impl Person {
      fn greet(&self) {
          println!("Hello, my name is {}!", self.name);
      }
  }

  fn main() {
      let alice = Person { name: String::from("Alice"), age: 30 };
      alice.greet(); // Call the greet method
  }
  ```

## Enums
- Enums allow you to define a type by enumerating its possible values.
- Example:
  ```rust
  enum Direction {
      North,
      South,
      East,
      West,
  }

  fn main() {
      let dir = Direction::North;
      match dir {
          Direction::North => println!("Going north!"),
          Direction::South => println!("Going south!"),
          Direction::East => println!("Going east!"),
          Direction::West => println!("Going west!"),
      }
  }
  ```


## Using Structs from Modules
To use a struct defined in another module (file), you need to make it public with `pub` and import it in your main file.

**Example:**

// In library.rs
```rust
pub struct Book {
    pub title: String,
    pub author: String,
    pub pages: u32,
}
```

> **Note:** In Rust, struct fields are private by default, even if the struct itself is public. To access or construct the struct from outside its module, you must mark each field with `pub`.


// In main.rs
```rust
mod library; // declare the module
use library::Book; // bring Book into scope

fn main() {
    let my_book = Book {
        title: String::from("Rust in Action"),
        author: String::from("Tim McNamara"),
        pages: 400,
    };
    println!("{} by {}, {} pages", my_book.title, my_book.author, my_book.pages);
}
```

This allows you to organize your code into modules and reuse structs across files.



---

**Next:** Collections and error handling in Rust.