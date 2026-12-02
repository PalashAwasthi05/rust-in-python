const fn factorial(n: u128) -> u128 { if n == 0 { 1 } else { n * factorial(n - 1) } }
const F30: u128 = factorial(30);
const fn sum_signed(xs: &[i128]) -> i128 { let mut s = 0; let mut i = 0; while i < xs.len() { s += xs[i]; i += 1; } s }
const S: i128 = sum_signed(&[-5, i128::MAX / 2, 7]);
fn main() { println!("{} {}", F30, S); }
