static mut HISTORY: [i32; 4] = [0; 4];
static mut POS: usize = 0;
unsafe fn log(v: i32) { unsafe { HISTORY[POS] = v; POS = (POS + 1) % 4; } }
fn main() {
    for v in [5, 6, 7, 8, 9] { unsafe { log(v) } }
    let snapshot = unsafe { *std::ptr::addr_of!(HISTORY) };
    match snapshot { [first, .., last] => println!("{} {} {:?}", first, last, snapshot) }
}
