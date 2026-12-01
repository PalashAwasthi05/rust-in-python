// error: attempt to compute `1_u32 - 2_u32`, which would overflow
const fn sub(a: u32, b: u32) -> u32 {
    a - b
}
fn main() {
    println!("start");
    let values = [0u8; sub(1, 2) as usize];
    println!("{}", values.len());
}
