use std::ffi::{c_char, c_int, c_double, CString};
extern "C" {
    fn printf(fmt: *const c_char, ...) -> c_int;
}
fn main() {
    println!("before");
    let name = CString::new("world").unwrap();
    unsafe {
        printf(c"hello %s %d\n".as_ptr(), name.as_ptr(), 42 as c_int);
        printf(c"%5.2f|%ld|%u|%c\n".as_ptr(), 3.14159 as c_double, 1234567890123i64, 7u32, 65 as c_int);
        let n = printf(c"%x %%\n".as_ptr(), 255 as c_int);
        println!("printed {}", n);
    }
    println!("after");
}
