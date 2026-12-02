use std::ffi::{c_char, CStr};
extern "C" { fn getenv(name: *const c_char) -> *const c_char; fn abs(x: i32) -> i32; }
fn main() {
    std::env::set_var("PROBE_VAR", "value42");
    let p = unsafe { getenv(c"PROBE_VAR".as_ptr()) };
    println!("{:?}", unsafe { CStr::from_ptr(p) });
    println!("{}", unsafe { getenv(c"SURELY_UNSET_VAR_X".as_ptr()) }.is_null());
    println!("{}", unsafe { abs(-9) });
}
