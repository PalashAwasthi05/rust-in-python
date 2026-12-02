#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct Rgba { r: u8, g: u8, b: u8, a: u8 }
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct Pair { lo: u16, hi: u16 }
fn main() {
    let c: Rgba = unsafe { std::mem::transmute(0x11223344u32) };
    println!("{:?}", c);
    let w: u32 = unsafe { std::mem::transmute(Pair { lo: 1, hi: 2 }) };
    println!("{:#x}", w);
    let arr: [u16; 2] = unsafe { std::mem::transmute(c) };
    println!("{:x?}", arr);
    let f: f32 = unsafe { std::mem::transmute(1u32 << 30) };
    println!("{}", f);
}
