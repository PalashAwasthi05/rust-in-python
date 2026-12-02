#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct Pixel { r: u8, g: u8, b: u8, a: u8 }
fn main() {
    let px = Pixel { r: 1, g: 2, b: 3, a: 4 };
    let v = unsafe { *(&px as *const Pixel as *const u32) };
    println!("{:#010x}", v);
    let word: u32 = 0x0a0b0c0d;
    let back = unsafe { *(&word as *const u32 as *const Pixel) };
    println!("{:?}", back);
}
