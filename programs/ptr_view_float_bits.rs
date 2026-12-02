fn main() {
    let f: f32 = 1.5;
    let p = &f as *const f32 as *const u32;
    let bits = unsafe { *p };
    println!("{:#x} {}", bits, bits == f.to_bits());
    let d: f64 = -2.25;
    let bytes = unsafe { std::slice::from_raw_parts(&d as *const f64 as *const u8, 8) };
    println!("{:?}", bytes);
    println!("{:?}", d.to_le_bytes());
}
