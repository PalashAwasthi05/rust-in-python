use std::ffi::{c_char, c_int, CStr};
extern "C" { fn snprintf(buf: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int; }
fn main() {
    let mut buf = [0 as c_char; 32];
    let n = unsafe { snprintf(buf.as_mut_ptr(), buf.len(), c"%d-%s-%.3f".as_ptr(), 12 as c_int, c"ab".as_ptr(), 1.5f64) };
    let s = unsafe { CStr::from_ptr(buf.as_ptr()) };
    println!("{} {:?}", n, s);
}
