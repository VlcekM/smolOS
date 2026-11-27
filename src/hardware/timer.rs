use super::mmio::{read_register, write_register};
use super::reset_manager::{self, Peripheral};

const TICK_CTRL: usize = 0x40108018;
const TICK_CYCLES: usize = 0x4010801C;

const TIMERAWL: usize = 0x400B0028;
const TIMER_PAUSE: usize = 0x400B0030;
const TIMER_SOURCE: usize = 0x400B0038;

pub fn init() {
    unsafe {
        reset_manager::release(Peripheral::Timer0);

        //stop the tick generator before configuring it
        write_register(TICK_CTRL, 0);

        while read_register(TICK_CTRL) & 2 != 0 {}

        // 12 MHz / 12 = 1 mhz
        write_register(TICK_CYCLES, 12);

        // use tick genreator as timer source
        write_register(TIMER_SOURCE, 0);
        write_register(TIMER_PAUSE, 0);

        // enable generation

        write_register(TICK_CTRL, 1);

        while read_register(TICK_CTRL) & 2 == 0 {}
    }
}

pub fn now() -> u32 {
    unsafe { read_register(TIMERAWL) }
}

/// Sleeps for ms
pub fn sleep(ms: u32) {
    let duration = ms.checked_mul(1000).expect("Sleep duration too large");

    let start = now();
    while now().wrapping_sub(start) < duration {
        core::hint::spin_loop();
    }
}
