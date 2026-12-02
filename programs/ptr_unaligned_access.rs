use std::ptr;
fn main() {
    let data: [u8; 7] = [0, 1, 2, 3, 4, 5, 6];
    let v = unsafe { ptr::read_unaligned(data.as_ptr().add(1) as *const u32) };
    println!("{:#x}", v);
    let mut buf = [0u8; 6];
    unsafe { ptr::write_unaligned(buf.as_mut_ptr().add(1) as *mut u16, 0xabcd) };
    println!("{:?}", buf);
    let p = data.as_ptr() as *const u16;
    let w = unsafe { p.add(1).read_unaligned() };
    println!("{:#x}", w);
}
