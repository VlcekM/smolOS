#![no_std]
#![no_main]

mod mmio;

use core::panic::PanicInfo;
use riscv_rt::entry;
use rp2350_riscv_linker as _;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[entry]
fn main() -> ! {
    unsafe {
        // Release GPIO hardware from reset.
        let mask = (1 << 6) | (1 << 9);
        let reset = mmio::read_register(0x40020000);

        mmio::write_register(0x40020000, reset & !mask);

        while mmio::read_register(0x40020008) & mask != mask {}

        // Select SIO for GPIO 25.
        mmio::write_register(0x400280CC, 5);

        // Configure the electrical pad.
        mmio::write_register(0x40038068, 0);

        // Enable GPIO 25 as an output.
        mmio::write_register(0xD0000038, 1 << 25);

        // Flash
        loop {
            mmio::write_register(0xD0000018, 1 << 25);
            for _ in 1..1_000_000 {
                core::hint::spin_loop();
            }
            mmio::write_register(0xD0000020, 1 << 25);
            for _ in 0..1_000_000 {
                core::hint::spin_loop();
            }
        }
    }
}
