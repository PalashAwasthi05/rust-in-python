use std::ptr::NonNull;
use std::mem::size_of;
fn main() {
    println!("{} {}", size_of::<NonNull<u8>>(), size_of::<Option<NonNull<u8>>>());
    let mut x = 3;
    let mut p = NonNull::from(&mut x);
    unsafe { *p.as_mut() += 4; }
    println!("{} {}", x, unsafe { p.read() });
    let arr = [1u16, 2, 3];
    let q = NonNull::new(arr.as_ptr() as *mut u16).unwrap();
    println!("{} {}", unsafe { q.add(2).read() }, unsafe { q.add(2).offset_from(q) });
}
