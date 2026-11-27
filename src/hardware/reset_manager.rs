//! Peripherals have to be either put into 'reset' or **released** from it to work. They all start in 'reset'.
use super::mmio;

#[allow(dead_code)]
const RESET: usize = 0x40020000;
#[allow(dead_code)]
const RESET_DONE: usize = RESET + 0x008;
#[allow(dead_code)]
const RESET_XOR: usize = RESET + 0x1000;
#[allow(dead_code)]
const RESET_SET: usize = RESET + 0x2000;
#[allow(dead_code)]
const RESET_CLR: usize = RESET + 0x3000;

#[derive(Clone, Copy)]
#[repr(u32)]
pub enum Peripheral {
    /// Used to control GPIO routing
    IoBank0 = 1 << 6,
    PadsBank0 = 1 << 9,
    Timer0 = 1 << 23,
}

pub fn release(peripheral: Peripheral) {
    let mask = peripheral as u32;

    unsafe {
        mmio::write_register(RESET_CLR, mask);

        while mmio::read_register(RESET_DONE) & mask != mask {
            core::hint::spin_loop();
        }
    }
}
