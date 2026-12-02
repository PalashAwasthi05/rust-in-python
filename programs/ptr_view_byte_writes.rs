fn main() {
    let mut x: u32 = 0;
    let p = &mut x as *mut u32 as *mut u8;
    unsafe {
        *p = 0xff;
        *p.add(2) = 0x01;
    }
    println!("{:#x}", x);
    let mut arr = [0u16; 4];
    let bp = arr.as_mut_ptr() as *mut u8;
    unsafe {
        for i in 0..8 {
            *bp.add(i) = i as u8;
        }
    }
    println!("{:?}", arr);
}
