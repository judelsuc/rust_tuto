# Exercise 2: ARM Cortex-M Target

Cross-compile a Rust program for an ARM Cortex-M microcontroller.
- Use `rustup target add thumbv7em-none-eabihf` to install the target.
- Write a program that toggles an LED (or just loops if no hardware is available).
- Build with `cargo build --target thumbv7em-none-eabihf`.
