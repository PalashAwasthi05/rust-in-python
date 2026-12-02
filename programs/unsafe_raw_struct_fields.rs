use std::ptr::addr_of_mut;
#[derive(Debug)]
struct P { x: i32, y: i32, tag: u8 }
fn main() {
    let mut p = P { x: 1, y: 2, tag: 0 };
    let raw: *mut P = &mut p;
    unsafe {
        let px = addr_of_mut!((*raw).x);
        *px += 10;
        (*raw).y *= 3;
        let pt = &mut (*raw).tag as *mut u8;
        pt.write(7);
    }
    println!("{:?}", p);
}
