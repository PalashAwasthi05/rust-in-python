use std::mem::MaybeUninit;
fn main() {
    let mut buf: [MaybeUninit<u32>; 5] = unsafe { MaybeUninit::uninit().assume_init() };
    let base = buf.as_mut_ptr() as *mut u32;
    for i in 0..5 { unsafe { base.add(i).write((i * i) as u32); } }
    let vals: [u32; 5] = unsafe { std::mem::transmute(buf) };
    println!("{:?}", vals);
    let mut one = MaybeUninit::<[u8; 3]>::uninit();
    let p = one.as_mut_ptr() as *mut u8;
    unsafe { p.write(1); p.add(1).write(2); p.add(2).write(3); }
    println!("{:?}", unsafe { one.assume_init() });
}
