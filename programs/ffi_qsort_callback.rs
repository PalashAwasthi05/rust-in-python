use std::ffi::{c_int, c_void};
extern "C" {
    fn qsort(base: *mut c_void, n: usize, size: usize, cmp: extern "C" fn(*const c_void, *const c_void) -> c_int);
}
extern "C" fn cmp_i32(a: *const c_void, b: *const c_void) -> c_int {
    let (x, y) = unsafe { (*(a as *const i32), *(b as *const i32)) };
    if x < y { -1 } else if x > y { 1 } else { 0 }
}
fn main() {
    let mut v = [5i32, -3, 9, 0, 2];
    unsafe { qsort(v.as_mut_ptr() as *mut c_void, v.len(), std::mem::size_of::<i32>(), cmp_i32) };
    println!("{:?}", v);
}
