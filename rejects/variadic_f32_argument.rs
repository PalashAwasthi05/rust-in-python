// error: can.t pass `f32` to variadic function
use std::ffi::{c_char, c_int};
extern "C" { fn printf(fmt: *const c_char, ...) -> c_int; }
fn main() { unsafe { printf(c"%f\n".as_ptr(), 1.5f32); } }
