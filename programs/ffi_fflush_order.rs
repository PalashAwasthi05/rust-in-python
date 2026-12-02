use std::ffi::{c_char, c_int, c_void};
extern "C" {
    fn printf(fmt: *const c_char, ...) -> c_int;
    fn fflush(stream: *mut c_void) -> c_int;
}
fn main() {
    println!("one");
    unsafe { printf(c"two\n".as_ptr()); fflush(std::ptr::null_mut()); }
    println!("three");
    unsafe { printf(c"four\n".as_ptr()); }
    println!("five");
}
