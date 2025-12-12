# Using Rust with Different Languages

Rust is designed to interoperate with other languages, making it a great choice for integrating with existing codebases or extending applications written in C, JavaScript, or Python.

## Rust and C
- Use Rust’s FFI (Foreign Function Interface) to call C code or expose Rust functions to C.
- Use the `extern "C"` keyword and `#[no_mangle]` attribute.
- You can call C functions from Rust by declaring them with `extern "C" { ... }` and linking to the compiled C library. For example:

  ```c
  // mylib.c
  #include <stdio.h>
  void hello_from_c() {
	  printf("Hello from C!\n");
  }
  int multiply(int a, int b) {
	  return a * b;
  }
  ```

  In Rust:
  ```rust
  extern "C" {
	  fn hello_from_c();
	  fn multiply(a: i32, b: i32) -> i32;
  }

  fn main() {
	  unsafe {
		  hello_from_c();
		  let result = multiply(3, 4);
		  println!("3 * 4 = {} (from C)", result);
	  }
  }
  ```

  To expose Rust functions to C, use `#[no_mangle]` and `extern "C"` on your Rust functions, then compile as a static or shared library.

## Rust and JavaScript (via WebAssembly)
- Compile Rust to WebAssembly (wasm) to run in the browser or Node.js.
- Use the `wasm-bindgen` crate to interface between Rust and JavaScript.
- Example: Exporting a Rust function to be called from JavaScript.

## Rust and Python
- Use the `pyo3` or `rust-cpython` crate to write Python modules in Rust.
- Example: Exposing a Rust function as a Python module.

---

## Examples

See the `examples` folder for code samples demonstrating Rust interop with C, JavaScript, and Python.

---

## Exercises

1. Write a Rust function and call it from C.
2. Compile a simple Rust function to WebAssembly and call it from JavaScript.
3. Create a Python module in Rust that adds two numbers.

See the `exercises` folder for more details and starter templates.
