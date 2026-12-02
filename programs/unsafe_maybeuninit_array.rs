use std::mem::MaybeUninit;
fn main() {
    let mut arr: [MaybeUninit<String>; 3] = [const { MaybeUninit::uninit() }; 3];
    for (i, slot) in arr.iter_mut().enumerate() { slot.write(format!("s{}", i)); }
    let arr: [String; 3] = unsafe { std::mem::transmute(arr) };
    println!("{:?}", arr);
    let mut x = MaybeUninit::<u64>::uninit();
    unsafe { x.as_mut_ptr().write(77); }
    println!("{}", unsafe { x.assume_init() });
}
