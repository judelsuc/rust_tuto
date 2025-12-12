// Rust function callable from C

#[no_mangle]
pub extern "C" fn add(a: i32, b: i32) -> i32 {
    a + b
}

// To call this from C, compile as a static or shared library and use:
// extern int add(int a, int b);

// ---

// Example: Calling a C function from Rust

// Suppose you have the following C code (in a file like mylib.c):
//
//   // mylib.c
//   #include <stdio.h>
//   void hello_from_c() {
//       printf("Hello from C!\n");
//   }
//   int multiply(int a, int b) {
//       return a * b;
//   }
//
// Compile this C code to a static/shared library and link it to your Rust project.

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
