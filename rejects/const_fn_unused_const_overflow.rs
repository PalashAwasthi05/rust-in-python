// error: attempt to compute `1_u32 - 2_u32`, which would overflow
const fn sub(a: u32, b: u32) -> u32 {
    a - b
}
const UNUSED: u32 = sub(1, 2);
fn main() {
    println!("start");
}
