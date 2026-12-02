use std::ffi::{c_char, c_int, CStr};
use std::os::raw::c_long;

extern "C" {
    fn abs(x: c_int) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn labs(x: c_long) -> c_long;
    fn atoi(s: *const c_char) -> c_int;
}

unsafe extern "C" {
    fn toupper(c: c_int) -> c_int;
    fn strchr(s: *const c_char, c: c_int) -> *const c_char;
}

#[no_mangle]
pub extern "C" fn double_it(x: i32) -> i32 {
    x * 2
}

extern "C" fn callback(value: c_int) -> c_int {
    value + 1
}

fn main() {
    let text = std::ffi::CString::new("hello").unwrap();
    unsafe {
        println!("{}", abs(-7));
        println!("{}", strlen(text.as_ptr()));
        println!("{}", labs(-1234567890123));
        println!("{}", atoi(c"42".as_ptr()));
        println!("{}", toupper('a' as c_int) as u8 as char);
        let found = strchr(text.as_ptr(), 'l' as c_int);
        println!("{}", CStr::from_ptr(found).to_str().unwrap());
        println!("{}", strchr(text.as_ptr(), 'z' as c_int).is_null());
    }
    println!("{}", double_it(21));
    let f: extern "C" fn(c_int) -> c_int = callback;
    println!("{}", f(4));
}
