#![no_std]
#![no_main]

mod hardware;

use core::panic::PanicInfo;
use hardware::{
    onboard_led::OnboardLed,
    reset_manager::{self, Peripheral},
};
use riscv_rt::entry;
use rp2350_riscv_linker as _;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[entry]
fn main() -> ! {
    // Release GPIO hardware from reset.
    reset_manager::release(Peripheral::IoBank0);
    reset_manager::release(Peripheral::PadsBank0);

    let mut led = OnboardLed::take().unwrap();

    // Flash
    loop {
        for _ in 1..1_000_000 {
            core::hint::spin_loop();
        }
        led.toggle();
    }
}
