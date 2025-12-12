# Mini Project: Command-Line To-Do List

In this final chapter, you'll apply what you've learned by building a simple command-line To-Do list application in Rust. This project will reinforce your understanding of variables, control flow, structs, enums, collections, error handling, traits, and modules.

## Project Overview
- The app allows users to add, list, and mark tasks as done.
- Tasks are stored in memory (no file/database persistence required).
- The app uses a loop to process user commands until the user chooses to exit.

## Learning Goals
- Practice struct and enum design
- Use vectors and string handling
- Implement basic error handling
- Organize code with modules
- Use traits for extensibility

## Suggested Features
- Add a new task (with a description)
- List all tasks (showing done/undone status)
- Mark a task as done
- Exit the program

---

## Extra Information: Macros, Introspection, and Closures in Rust

### Macros and Introspection

Rust does not have runtime reflection, but it supports powerful compile-time code generation using macros. Procedural macros can analyze the structure of your code (like structs) and generate additional code based on their fields.

**How does a macro get struct members and add methods?**

- When you write a procedural macro, Rust gives you the struct definition as a syntax tree (TokenStream).
- The macro can parse this tree to extract the names and types of all fields.
- The macro can then generate new code, such as methods, and attach them to the struct.

**Example:**

Suppose you have a struct:

```rust
struct Person {
    name: String,
    age: u32,
}
```

A procedural macro could generate a method that prints all fields:

```rust
impl Person {
    pub fn print_fields(&self) {
        println!("name: {}", self.name);
        println!("age: {}", self.age);
    }
}
```

This is similar to what the `#[derive(Debug)]` macro does: it generates code to print all fields for debugging.

**Example procedural macro usage:**


```toml
[lib]
proc-macro = true

[dependencies]
syn = "2"
quote = "1"
proc-macro2 = "1"
```

```rust
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(MyPrintFields)]
pub fn my_print_fields_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = &input.ident;
    let fields = if let syn::Data::Struct(syn::DataStruct { fields: syn::Fields::Named(ref fields), .. }) = input.data {
        &fields.named
    } else {
        panic!("MyPrintFields only works on structs with named fields");
    };

    let field_names = fields.iter().map(|f| &f.ident);
    let field_names_str = fields.iter().map(|f| f.ident.as_ref().unwrap().to_string());

    let expanded = quote! {
        impl #name {
            pub fn print_fields(&self) {
                #(println!("{}: {:?}", #field_names_str, &self.#field_names);)*
            }
        }
    };

    TokenStream::from(expanded)
}
```

```rust
#[derive(MyPrintFields)]
struct Person {
    name: String,
    age: u32,
}
```

The macro `MyPrintFields` would generate the `print_fields` method automatically.

### Closures

Closures in Rust are anonymous functions you can store in variables or pass as arguments. They are defined using vertical bars for parameters, like `|x| x + 1`.

**Example:**

```rust
let add_one = |x| x + 1;
println!("{}", add_one(5)); // prints 6
```

In the To-Do app, closures are used to filter tasks:

```rust
let remaining: Vec<&Task> = tasks.iter().filter(|t| !t.done).collect();
```

Here, `|t| !t.done` is a closure that returns `true` for tasks that are not done, allowing you to easily select only the remaining tasks.

---

- See the `examples` folder for a sample implementation.
- Try the exercises to extend the project or add new features!
