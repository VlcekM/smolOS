use crate::mmio;
use core::sync::atomic::{AtomicBool, Ordering};

const LED_PIN: u8 = 25;
const LED_MASK: u32 = 1 << LED_PIN;

const GPIO_CTRL: usize = 0x400280CC;
const GPIO_PAD: usize = 0x40038068;

const GPIO_OUT: usize = 0xD0000010;
const GPIO_OUT_SET: usize = 0xD0000018;
const GPIO_OUT_CLR: usize = 0xD0000020;
const GPIO_OUT_XOR: usize = 0xD0000028;

const GPIO_OE: usize = 0xD0000030;
const GPIO_OE_SET: usize = 0xD0000038;
const GPIO_OE_CLR: usize = 0xD0000040;
const GPIO_OE_XOR: usize = 0xD0000048;

static TAKEN: AtomicBool = AtomicBool::new(false);

pub struct OnboardLed {
    _private: (),
}

impl OnboardLed {
    pub fn take() -> Option<Self> {
        if TAKEN.swap(true, Ordering::AcqRel) {
            return None;
        }

        Some(Self { _private: () })
    }

    fn new() -> Self {
        unsafe {
            // Let SIO control the pin
            mmio::write_register(GPIO_CTRL, 5); // 5 = FUNCSEL : SIO

            // Configure the electrical pad.
            mmio::write_register(GPIO_PAD, 0);

            // Enable GPIO 25 as an output.
            mmio::write_register(GPIO_OE_SET, LED_MASK);

            Self { _private: () }
        }
    }

    pub fn on(&mut self) {
        unsafe {
            mmio::write_register(GPIO_OUT_SET, LED_MASK);
        }
    }

    pub fn off(&mut self) {
        unsafe {
            mmio::write_register(GPIO_OUT_CLR, LED_MASK);
        }
    }

    pub fn toggle(&mut self) {
        unsafe {
            mmio::write_register(GPIO_OUT_XOR, LED_MASK);
        }
    }

    pub fn is_on(&self) -> bool {
        unsafe { LED_MASK & mmio::read_register(GPIO_OUT) != 0 }
    }
}
