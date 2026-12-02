const fn factorial(n: u64) -> u64 {
    if n == 0 { 1 } else { n * factorial(n - 1) }
}

const fn fib(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fib(n - 1) + fib(n - 2),
    }
}

const fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        return a;
    }
    gcd(b, a % b)
}

const FACT_10: u64 = factorial(10);
const FIB_15: u32 = fib(15);
static GCD: u32 = gcd(1071, 462);
const TABLE: [u64; 4] = [factorial(1), factorial(3), factorial(5), factorial(7)];

fn main() {
    println!("10! = {}", FACT_10);
    println!("fib(15) = {}", FIB_15);
    println!("gcd = {}", GCD);
    println!("table = {:?}", TABLE);
    let buffer = [0u8; factorial(4) as usize];
    println!("buffer len = {}", buffer.len());
    println!("runtime 12! = {}", factorial(12));
    const LOCAL: u32 = fib(10) * 2;
    println!("local = {}", LOCAL);
}
