const fn first_square_above(n: u64) -> u64 {
    let mut i = 0;
    'outer: loop {
        i += 1;
        let mut j = 0;
        while j < 3 { if i * i > n { break 'outer i * i; } j += 1; }
    }
}
const fn collatz(mut n: u64) -> usize { let mut s = 0; loop { if n == 1 { break s; } n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 }; s += 1; } }
const STEPS: usize = collatz(27);
fn main() { println!("{} {}", first_square_above(50), STEPS); let a = [0u8; STEPS]; println!("{}", a.len()); }
