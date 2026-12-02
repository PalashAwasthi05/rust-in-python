use std::ffi::{c_char, c_long, CStr};
extern "C" { fn strtol(s: *const c_char, end: *mut *mut c_char, base: i32) -> c_long; }
fn main() {
    let text = c"123abc";
    let mut end: *mut c_char = std::ptr::null_mut();
    let n = unsafe { strtol(text.as_ptr(), &mut end, 10) };
    let rest = unsafe { CStr::from_ptr(end) };
    println!("{} {:?}", n, rest);
}
