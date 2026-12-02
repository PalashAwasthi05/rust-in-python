use std::mem::{align_of, size_of};
#[repr(C)]
struct S { a: u8, b: u32, c: u16 }
fn main() {
    println!("{} {} {} {}", align_of::<u8>(), align_of::<u64>(), align_of::<S>(), size_of::<S>());
    let arr = [0u8; 16];
    let p = arr.as_ptr();
    let off = p.align_offset(4);
    println!("{}", off < 4);
    let q = unsafe { p.add(off) };
    println!("{}", (q as usize) % 4);
    println!("{}", align_of::<[u16; 3]>());
    println!("{}", std::mem::align_of_val(&3u64));
}
