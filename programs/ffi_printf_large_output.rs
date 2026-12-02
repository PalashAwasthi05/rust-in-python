use std::ffi::{c_char, c_int};
extern "C" { fn printf(fmt: *const c_char, ...) -> c_int; }
fn main() {
    for i in 0..400 {
        if i % 50 == 0 { println!("rust line {}", i); }
        unsafe { printf(c"c line %03d abcdefghij\n".as_ptr(), i as c_int); }
    }
    println!("end");
}
