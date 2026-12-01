const fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    let mut i = 1;
    while i <= n {
        total += i;
        i += 1;
    }
    total
}

const fn count_bits(mut value: u64) -> u32 {
    let mut count = 0;
    loop {
        if value == 0 {
            break;
        }
        count += (value & 1) as u32;
        value >>= 1;
    }
    count
}

const fn sum_squares(n: u32) -> u32 {
    let mut total = 0;
    let mut i = 0;
    while i < n {
        total += i * i;
        i += 1;
    }
    total
}

const fn first_multiple(of: u32, above: u32) -> u32 {
    let mut candidate = above + 1;
    let found = loop {
        if candidate % of == 0 {
            break candidate;
        }
        candidate += 1;
    };
    found
}

const fn collatz_steps(mut n: u64) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}

const fn skip_odds(limit: u32) -> u32 {
    let mut total = 0;
    let mut i = 0;
    while i < limit {
        i += 1;
        if i % 2 == 1 {
            continue;
        }
        total += i;
    }
    total
}

const fn nested(n: u32) -> u32 {
    let mut total = 0;
    let mut i = 0;
    'outer: while i < n {
        let mut j = 0;
        while j < n {
            if i * j > 6 {
                i += 1;
                continue 'outer;
            }
            total += i * j;
            j += 1;
        }
        i += 1;
    }
    total
}

const SUM: u32 = sum_to(100);
const BITS: u32 = count_bits(0b1011_0110_1111);
const SQUARES: u32 = sum_squares(10);
static MULTIPLE: u32 = first_multiple(7, 50);
const STEPS: u32 = collatz_steps(27);
const EVENS: u32 = skip_odds(10);
const NESTED: u32 = nested(5);

fn main() {
    println!("{SUM} {BITS} {SQUARES} {MULTIPLE} {STEPS} {EVENS} {NESTED}");
    let lengths = [0i32; sum_to(4) as usize];
    println!("{}", lengths.len());
    println!("{}", sum_to(10) + count_bits(255));
}
