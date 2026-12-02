// error: use of extern static is unsafe
use std::ffi::c_char;
extern "C" { static environ: *const *const c_char; }
fn main() { let e = environ; println!("{}", e.is_null()); }
