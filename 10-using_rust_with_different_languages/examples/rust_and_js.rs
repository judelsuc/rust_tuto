// Rust function exported to JavaScript via wasm-bindgen

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

// Build with wasm-pack and import in JavaScript.
