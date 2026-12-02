use std::ptr;
fn main() {
    let src: [u32; 2] = [0x04030201, 0x08070605];
    let mut dst = [0u8; 8];
    unsafe {
        ptr::copy_nonoverlapping(src.as_ptr() as *const u8, dst.as_mut_ptr(), 8);
    }
    println!("{:?}", dst);
    let mut back = [0u16; 4];
    unsafe {
        ptr::copy_nonoverlapping(dst.as_ptr(), back.as_mut_ptr() as *mut u8, 8);
    }
    println!("{:x?}", back);
}
