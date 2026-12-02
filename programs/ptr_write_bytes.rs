fn main() {
    let mut a = [0u32; 3];
    unsafe { std::ptr::write_bytes(a.as_mut_ptr(), 0xAB, 2); }
    println!("{:x?}", a);
    let mut b = [1u8; 4];
    unsafe { std::ptr::write_bytes(b.as_mut_ptr().add(1), 0, 2); }
    println!("{:?}", b);
}
