const fn divmod(a: u32, b: u32) -> (u32, u32) { (a / b, a % b) }
const fn digits(mut n: u32) -> usize { let mut c = 1; while n >= 10 { let (q, _) = divmod(n, 10); n = q; c += 1; } c }
const D: usize = digits(123456);
const QR: (u32, u32) = divmod(47, 5);
fn main() { let pad = ['-'; D]; println!("{} {:?} {}", D, QR, pad.iter().collect::<String>()); }
