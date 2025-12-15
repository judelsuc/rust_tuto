// Example: Rust function for WebAssembly

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn double(x: i32) -> i32 {
    x * 2
}

// Build with: wasm-pack build --target web
