// Example: Rust code for ARM Cortex-M (embedded)

#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;

#[entry]
fn main() -> ! {
    // On real hardware, you might blink an LED here
    loop {}
}

// Build with: cargo build --target thumbv7em-none-eabihf
