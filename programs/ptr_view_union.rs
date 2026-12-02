#[repr(C)]
union Bits { word: u64, halves: [u32; 2], bytes: [u8; 8] }
fn main() {
    let mut b = Bits { word: 0x0102030405060708 };
    unsafe {
        println!("{:x?} {:x?}", b.halves, b.bytes);
        b.bytes[0] = 0xff;
        println!("{:#x}", b.word);
        let p = &mut b as *mut Bits as *mut u32;
        *p.add(1) = 0;
        println!("{:#x}", b.word);
    }
}
