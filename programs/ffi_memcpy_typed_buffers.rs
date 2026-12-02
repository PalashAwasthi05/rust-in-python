use std::ffi::{c_char, c_void, CStr};
extern "C" {
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn strlen(s: *const c_char) -> usize;
    fn memset(s: *mut c_void, c: i32, n: usize) -> *mut c_void;
}
fn main() {
    let src: [u32; 2] = [0x64636261, 0x00686766];
    let mut dst = [0u8; 8];
    unsafe {
        memcpy(dst.as_mut_ptr() as *mut c_void, src.as_ptr() as *const c_void, 8);
        println!("{:?} {}", dst, strlen(dst.as_ptr() as *const c_char));
        println!("{:?}", CStr::from_ptr(dst.as_ptr() as *const c_char));
        let mut w = [0u16; 3];
        memset(w.as_mut_ptr() as *mut c_void, 1, 4);
        println!("{:?}", w);
    }
}
