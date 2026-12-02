fn main() {
    let x: u32 = 0x12345678;
    let p = &x as *const u32 as *const u8;
    unsafe {
        for i in 0..4 {
            print!("{:02x} ", *p.add(i));
        }
    }
    println!();
    println!("{:?}", x.to_ne_bytes());
}
