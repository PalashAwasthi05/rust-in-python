// error: attempt to divide `1_u32` by zero
const fn div(a: u32, b: u32) -> u32 {
    a / b
}
const Q: u32 = div(1, 0);
fn main() {
    println!("start");
    println!("{}", Q);
}
