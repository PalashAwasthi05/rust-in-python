use std::mem;

fn main() {
    let bits: u32 = unsafe { mem::transmute(1.5f32) };
    println!("{:#x}", bits);
    let f: f64 = unsafe { mem::transmute(0x4000000000000000u64) };
    println!("{}", f);
    let bytes: [u8; 4] = unsafe { mem::transmute(0x01020304u32) };
    println!("{:?}", bytes);
    let n = unsafe { mem::transmute::<[u8; 2], u16>([1, 2]) };
    println!("{}", n);
    let c: char = unsafe { mem::transmute(0x41u32) };
    let u: u32 = unsafe { mem::transmute('z') };
    println!("{} {}", c, u);
    let i: i32 = unsafe { mem::transmute(u32::MAX) };
    println!("{}", i);
    let arr: [u16; 2] = unsafe { mem::transmute([1u8, 0, 2, 0]) };
    println!("{:?}", arr);
    let back: f32 = unsafe { mem::transmute::<u32, f32>(0x3f800000) };
    println!("{}", back);
    let flag: bool = unsafe { mem::transmute(1u8) };
    println!("{}", flag);
    let mut slot = mem::MaybeUninit::<i32>::uninit();
    slot.write(5);
    println!("{}", unsafe { slot.assume_init() });
    let made = mem::MaybeUninit::new(9u8);
    println!("{}", unsafe { made.assume_init() });
    let mut cell = mem::MaybeUninit::<[u8; 3]>::uninit();
    unsafe {
        cell.as_mut_ptr().write([7, 8, 9]);
        println!("{:?}", cell.assume_init_ref());
    }
}
