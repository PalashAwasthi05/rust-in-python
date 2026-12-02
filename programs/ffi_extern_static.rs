use std::ffi::{c_char, CStr};
extern "C" {
    static environ: *const *const c_char;
}
fn main() {
    let first = unsafe { *environ };
    println!("{}", !first.is_null());
    let _ = unsafe { CStr::from_ptr(first) }.to_str().is_ok();
    println!("ok");
}
