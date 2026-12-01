// error: attempt to compute `6_u8 \* 120_u8`, which would overflow
const fn factorial(n: u8) -> u8 {
    if n == 0 { 1 } else { n * factorial(n - 1) }
}
const BIG: u8 = factorial(6);
fn main() {
    println!("start");
    println!("{}", BIG);
}
