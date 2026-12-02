use std::ffi::{c_char, c_double, c_int, c_long, CString};
extern "C" { fn printf(fmt: *const c_char, ...) -> c_int; }
fn main() {
    let s = CString::new("text").unwrap();
    unsafe {
        printf(c"[%-6s][%6.2e][%lld][%c][%5d][%x]\n".as_ptr(), s.as_ptr(), 12345.678 as c_double, -9i64, 'z' as c_int, 42, 3054);
        printf(c"%ld %u %lu\n".as_ptr(), -1 as c_long, u32::MAX, usize::MAX);
    }
}
