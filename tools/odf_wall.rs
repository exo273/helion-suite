// Test-only GNU/Linux shim. Freeze civil time for the LibreOffice child.
// Forward monotonic timers and all other clocks to glibc.
#![cfg(all(target_os = "linux", target_env = "gnu", target_pointer_width = "64"))]
use std::ffi::c_int;
unsafe extern "C" {
    fn __clock_gettime(clock: c_int, out: *mut [i64; 2]) -> c_int;
}
#[unsafe(no_mangle)]
unsafe extern "C" fn clock_gettime(clock: c_int, out: *mut [i64; 2]) -> c_int {
    if clock != 0 {
        return unsafe { __clock_gettime(clock, out) };
    }
    if out.is_null() {
        return -1;
    }
    // 2024-02-29 17:30 UTC, crossing into March in UTC+13.
    unsafe { out.write([1709227800, 0]) };
    0
}
