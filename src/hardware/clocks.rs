use super::mmio::{read_register, write_register};

const XOSC_CTRL: usize = 0x40048000;
const XOSC_STATUS: usize = 0x40048004;
const XOSC_STARTUP: usize = 0x4004800C;
const XOSC_STABLE_MASK: u32 = 1 << 31;

const CLK_REF_CTRL: usize = 0x40010030;
const CLK_REF_DIV: usize = 0x40010034;
const CLK_REF_SELECTED: usize = 0x40010038;

pub fn init() {
    unsafe {
        // Start the crystal oscillator if needed
        if read_register(XOSC_STATUS) & XOSC_STABLE_MASK == 0 {
            write_register(XOSC_STARTUP, 47); //approximately 1ms
            write_register(XOSC_CTRL, 0x00FABAA0); // oscillator frequency range of 1-15mhz

            while read_register(XOSC_STATUS) & XOSC_STABLE_MASK == 0 {}
        }

        // Reference clock divisor = 1
        write_register(CLK_REF_DIV, 1 << 16);

        // Select XOSC as the reference clock
        write_register(CLK_REF_CTRL, 2);

        while read_register(CLK_REF_SELECTED) & (1 << 2) == 0 {}
    }
}
