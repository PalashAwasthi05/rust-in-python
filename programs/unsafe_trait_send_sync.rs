unsafe trait Zeroable { fn zeroed() -> Self; }
unsafe impl Zeroable for u32 { fn zeroed() -> Self { 0 } }
unsafe impl Zeroable for [u8; 4] { fn zeroed() -> Self { [0; 4] } }
fn make<T: Zeroable>() -> T { T::zeroed() }
struct Wrapper(*mut i32);
unsafe impl Send for Wrapper {}
unsafe impl Sync for Wrapper {}
fn main() {
    let a: u32 = make();
    let b: [u8; 4] = make();
    println!("{} {:?}", a, b);
    let mut x = 5;
    let w = Wrapper(&mut x);
    unsafe { *w.0 += 1; }
    println!("{}", x);
}
