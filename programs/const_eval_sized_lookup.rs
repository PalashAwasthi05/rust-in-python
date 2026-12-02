const fn fib(n: usize) -> usize { if n < 2 { n } else { fib(n - 1) + fib(n - 2) } }
const fn squares<const N: usize>() -> [u64; N] {
    let mut a = [0u64; N];
    let mut i = 0;
    while i < N { a[i] = (i * i) as u64; i += 1; }
    a
}
const SQ: [u64; fib(7)] = squares::<{ fib(7) }>();
fn main() {
    println!("{} {:?}", SQ.len(), &SQ[..5]);
    let t: [char; fib(5)] = ['x'; fib(5)];
    println!("{:?}", t);
}
