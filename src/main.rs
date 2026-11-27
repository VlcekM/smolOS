#![no_std]
#![no_main]

mod hardware;

use core::panic::PanicInfo;
use hardware::{
    clocks,
    onboard_led::OnboardLed,
    reset_manager::{self, Peripheral},
    timer,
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

    clocks::init();
    timer::init();

    let mut led = OnboardLed::take().unwrap();

    // Flash
    loop {
        led.toggle();
        timer::sleep(500);
    }
}
