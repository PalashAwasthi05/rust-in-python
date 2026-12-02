use std::ffi::{c_int, c_void};
#[repr(C)] #[derive(Debug, Clone, Copy)] struct Item { key: u32, weight: f64 }
extern "C" { fn qsort(base: *mut c_void, n: usize, size: usize, cmp: extern "C" fn(*const c_void, *const c_void) -> c_int); }
extern "C" fn by_weight(a: *const c_void, b: *const c_void) -> c_int {
    let (a, b) = unsafe { (&*(a as *const Item), &*(b as *const Item)) };
    a.weight.partial_cmp(&b.weight).unwrap() as c_int
}
fn main() {
    let mut items = [Item { key: 1, weight: 2.5 }, Item { key: 2, weight: -1.0 }, Item { key: 3, weight: 0.25 }];
    unsafe { qsort(items.as_mut_ptr() as *mut c_void, items.len(), std::mem::size_of::<Item>(), by_weight); }
    println!("{:?}", items);
}
