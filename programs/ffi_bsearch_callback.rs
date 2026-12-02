use std::ffi::{c_int, c_void};
extern "C" {
    fn bsearch(key: *const c_void, base: *const c_void, n: usize, size: usize,
               cmp: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int) -> *mut c_void;
}
unsafe extern "C" fn cmp(a: *const c_void, b: *const c_void) -> c_int {
    let (a, b) = unsafe { (*(a as *const u64), *(b as *const u64)) };
    a.cmp(&b) as c_int
}
fn main() {
    let data = [2u64, 3, 5, 7, 11, 13];
    for key in [7u64, 8] {
        let found = unsafe { bsearch(&key as *const u64 as *const c_void, data.as_ptr() as *const c_void, data.len(), 8, cmp) };
        if found.is_null() { println!("{} missing", key); }
        else { println!("{} at {}", key, unsafe { (found as *const u64).offset_from(data.as_ptr()) }); }
    }
}
