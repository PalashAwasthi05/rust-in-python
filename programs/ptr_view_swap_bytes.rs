fn swap_endian(x: &mut u32) {
    let p = x as *mut u32 as *mut u8;
    unsafe {
        std::ptr::swap(p, p.add(3));
        std::ptr::swap(p.add(1), p.add(2));
    }
}
fn main() {
    let mut x = 0x11223344u32;
    swap_endian(&mut x);
    println!("{:#x} {}", x, x == 0x11223344u32.swap_bytes());
}
