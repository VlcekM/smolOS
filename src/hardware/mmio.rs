//! Unsafe fns to read/write registers directly

pub unsafe fn read_register(address: usize) -> u32 {
    unsafe { (address as *const u32).read_volatile() }
}

pub unsafe fn write_register(address: usize, value: u32) {
    unsafe {
        (address as *mut u32).write_volatile(value);
    };
}
