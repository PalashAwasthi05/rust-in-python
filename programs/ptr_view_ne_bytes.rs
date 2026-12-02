fn main() {
    let vals: [i64; 3] = [-1, 42, i64::MIN];
    for v in vals {
        let viaptr: [u8; 8] = unsafe { *(&v as *const i64 as *const [u8; 8]) };
        println!("{} {:?}", viaptr == v.to_ne_bytes(), viaptr);
    }
    let bytes = [0x00u8, 0x00, 0x80, 0x3f];
    let f = unsafe { *(bytes.as_ptr() as *const f32) };
    println!("{}", f);
    println!("{}", f32::from_ne_bytes(bytes));
}
