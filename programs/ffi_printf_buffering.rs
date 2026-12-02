use std::os::raw::{c_char, c_int};
extern "C" { fn printf(fmt: *const c_char, ...) -> c_int; }
fn main() {
    let f: f64 = 2.5;
    unsafe {
        printf(b"%.1f %s\n\0".as_ptr() as *const c_char, f, c"ok".as_ptr());
        let mut x = 5;
        printf(c"%d\n".as_ptr(), x);
        x += 1;
        printf(c"%d %d\n".as_ptr(), x, x * 2);
    }
    print!("no newline then ");
    unsafe { printf(c"C\n".as_ptr()); }
    println!("end");
}
