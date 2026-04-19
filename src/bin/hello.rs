#![no_main]
#![no_std]

use panic_btn as _; // global logger + panicking-behavior + memory layout

#[cortex_m_rt::entry]
fn main() -> ! {
    defmt::println!("Hello, world!");

    panic_btn::exit()
}
