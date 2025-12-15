# Cross-compilation in Rust

Cross-compilation allows you to build Rust programs for platforms other than your current one (e.g., ARM Cortex-M, WebAssembly, etc.). This is useful for embedded development, web, and more.

## Tools and Libraries
- Use `rustup` to install and manage toolchains for different targets.
- Popular tools: `cross`, `cargo-xbuild`, `wasm-pack`.
- Libraries: `embedded-hal` for embedded, `wasm-bindgen` for WebAssembly.

## Project Structure for Multiple Targets
- Organize code with modules and conditional compilation (`cfg` attributes).

  The `cfg` attribute in Rust allows you to include or exclude code depending on the target platform, features, or other compile-time conditions. This is useful for writing code that works across multiple platforms or configurations.

  **Basic usage:**
  ```rust
  #[cfg(target_arch = "wasm32")]
  fn platform_message() {
	  println!("Running on WebAssembly!");
  }

  #[cfg(target_arch = "arm")]
  fn platform_message() {
	  println!("Running on ARM!");
  }

  #[cfg(not(any(target_arch = "wasm32", target_arch = "arm")))]
  fn platform_message() {
	  println!("Running on another platform!");
  }
  ```

  You can also use `cfg!` as a macro in code:
  ```rust
  if cfg!(target_os = "windows") {
	  println!("This is Windows");
  } else {
	  println!("This is not Windows");
  }
  ```

  For more complex cases, you can use custom features in Cargo.toml and check them with `#[cfg(feature = "myfeature")]`.
- Example: Place platform-specific code in separate modules/files.
- Use features in Cargo.toml to enable/disable code for different targets.

## Setting Up the Toolchain
- Install the target with `rustup target add <target-triple>` (e.g., `thumbv7em-none-eabihf` for Cortex-M, `wasm32-unknown-unknown` for WebAssembly).
- Use `cargo build --target <target-triple>` to build for the target.
- For embedded, you may need a linker script and a probe/debugger.

---

## Examples

See the `examples` folder for code samples targeting Cortex-M and WebAssembly.

---

## Exercises

1. Build a simple Rust program for WebAssembly and run it in the browser.
2. Cross-compile a Rust binary for ARM Cortex-M and flash it to a microcontroller (if available).
3. Use conditional compilation to print a different message depending on the target platform.

See the `exercises` folder for more details and starter templates.
