use std::ffi::c_int;
extern "C" { fn printf(fmt: *const std::ffi::c_char, ...) -> c_int; fn puts(s: *const std::ffi::c_char) -> c_int; }
fn main() {
    for i in 0..3 {
        print!("rust {} ", i);
        unsafe { printf(c"c %d\n".as_ptr(), i as c_int); }
    }
    unsafe { puts(c"puts line".as_ptr()); }
    println!("done");
}
