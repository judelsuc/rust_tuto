# Introduction to Rust

Welcome to Rust! In this chapter, you'll learn what Rust is, why it's popular, and how to set up your environment to start coding.

## What is Rust?
Rust is a modern, systems-level programming language focused on safety, speed, and concurrency. It prevents common bugs such as null pointer dereferencing and data races at compile time.

### Key Features
- Memory safety without garbage collection
- Zero-cost abstractions
- Fearless concurrency
- Strong type system
- Great tooling (Cargo, rustup, etc.)

## Why Use Rust?
- Safe and fast code
- Excellent for systems programming, web servers, CLI tools, and more
- Growing community and ecosystem


## Setting Up Rust
1. **Install Rust**: Visit [https://rustup.rs](https://rustup.rs) and follow the instructions for your OS.
2. **Install GCC (MinGW) for Windows using MSYS2**:
    - Download and install MSYS2 from [https://www.msys2.org/](https://www.msys2.org/)
    - Open the MSYS2 terminal and update the package database:
       - `pacman -Syu`
    - Close and reopen the MSYS2 terminal, then install the MinGW-w64 GCC toolchain:
       - For 64-bit: `pacman -S mingw-w64-x86_64-gcc`
    - Add the `C:\msys64\mingw64\bin` directory to your system `PATH` environment variable.
    - Open a new terminal (not MSYS2) and run: `gcc --version` to verify the installation.
3. **Configure Rust to Use GCC**:
   - When installing Rust with rustup, choose the "default host" as `x86_64-pc-windows-gnu` (not MSVC).
   - If Rust is already installed, you can add the GNU toolchain with:
     - `rustup toolchain install stable-x86_64-pc-windows-gnu`
     - `rustup default stable-x86_64-pc-windows-gnu`
   - You can check your toolchain with `rustup show`.
4. **Verify Installation**:
   - Open a terminal and run: `rustc --version` and `cargo --version`
5. **Hello, World!**
   - Create a new project: `cargo new hello_rust`
   - Navigate to the project: `cd hello_rust`
   - Build and run: `cargo run`


## Compiling and Running a Single Example File
You can compile and run a standalone Rust file (not part of a Cargo project) using the `rustc` command directly:

1. Open a terminal and navigate to the folder containing your `.rs` file (e.g., `cd introduction_to_rust/examples`).
2. Compile the file:
   - `rustc hello_world.rs`
3. This will produce an executable (e.g., `hello_world.exe` on Windows).
4. Run the executable:
   - On Windows: `hello_world.exe`
   - On Linux/macOS: `./hello_world`

This is useful for quickly testing small examples without creating a full Cargo project.


## Operators in Rust
Rust supports a variety of operators for working with values:
- **Unary operators**: operate on a single value (e.g., `-a` for negation, `!a` for logical NOT, `*a` for dereference).
- **Binary operators**: operate on two values (e.g., `+`, `-`, `*`, `/`, `%` for arithmetic; `==`, `!=`, `<`, `>` for comparison; `&&`, `||` for logical operations; `&`, `|`, `^`, `<<`, `>>` for bitwise operations).

You will see these operators in action throughout the course. For a full list and detailed examples, see the dedicated chapter on operators.

### Note on Power Operator
Rust does not have a built-in power operator like `**` (as in Python) or `^` (as in some other languages). To perform exponentiation, use the `pow` method for integers (e.g., `x.pow(3)`) or the `powf`/`powi` methods for floating-point numbers (e.g., `x.powf(2.0)`).

## Rust Naming Conventions
Rust follows specific naming conventions to make code more readable and consistent:
- **Variables and functions:** use snake_case (e.g., `my_variable`, `do_something()`)
- **Structs and enums:** use CamelCase (e.g., `MyStruct`, `MyEnum`)
- **Constants and statics:** use SCREAMING_SNAKE_CASE (e.g., `MAX_POINTS`)
- **Traits:** use CamelCase (e.g., `Display`, `Write`)

Following these conventions helps your code fit in with the wider Rust ecosystem and makes it easier for others to read and maintain.

## Your First Rust Program
Let's write a simple "Hello, world!" program. See the `examples` folder for the code.

---

**Next:** Explore Rust's basic syntax and data types.