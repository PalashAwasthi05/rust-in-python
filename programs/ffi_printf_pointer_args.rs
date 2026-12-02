use std::ffi::{c_char, c_int, c_void};
extern "C" { fn printf(fmt: *const c_char, ...) -> c_int; }
fn main() {
    let p: *const c_void = std::ptr::null();
    unsafe { printf(c"%p %lu %hhd\n".as_ptr(), p, 18446744073709551615u64, -1i32); }
}
