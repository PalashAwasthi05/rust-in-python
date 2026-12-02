static mut COUNT: usize = 0;
static mut LOG: [u8; 4] = [0; 4];
fn record(b: u8) {
    unsafe {
        LOG[COUNT % 4] = b;
        COUNT += 1;
    }
}
fn main() {
    for b in 1..=6 { record(b); }
    unsafe {
        let p = &raw const LOG;
        println!("{} {:?}", COUNT, *p);
        let c = &raw mut COUNT;
        *c += 10;
        println!("{}", *c);
    }
}
