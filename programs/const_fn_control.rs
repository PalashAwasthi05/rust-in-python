#[derive(Debug, Clone, Copy)]
struct Config {
    width: u32,
    height: u32,
    depth: u8,
}

const DEFAULT: Config = Config { width: 4, height: 3, depth: 1 };

const fn deeper(base: Config, extra: u8) -> Config {
    Config { depth: base.depth + extra, ..base }
}

const fn area(config: Config) -> u32 {
    config.width * config.height
}

const fn classify(n: i32) -> char {
    match (n < 0, n % 2 == 0) {
        (true, _) => 'n',
        (false, true) => 'e',
        (false, false) => 'o',
    }
}

const fn find_index(values: [u16; 6], target: u16) -> i32 {
    let mut i = 0;
    while i < values.len() {
        if values[i] == target {
            return i as i32;
        }
        i += 1;
    }
    -1
}

const fn first_square_above(limit: u64) -> u64 {
    let mut n = 0;
    let result = 'search: loop {
        n += 1;
        let mut k = 0;
        while k <= n {
            if k * k == n && n > limit {
                break 'search n;
            }
            k += 1;
        }
    };
    result
}

const fn digits(mut n: u64) -> [u8; 8] {
    let mut out = [0u8; 8];
    let mut i = 8;
    while n > 0 && i > 0 {
        i -= 1;
        out[i] = (n % 10) as u8;
        n /= 10;
    }
    out
}

const fn grade(score: u8) -> u8 {
    match score {
        90..=100 => b'A',
        80..=89 => b'B',
        0..=79 => b'C',
        _ => b'?',
    }
}

const fn shifted(x: u32) -> u32 {
    let a = x << 3;
    let b = a >> 1;
    let c = !b & 0xff;
    a ^ b | c
}

const fn power_sum(base: u64, count: u32) -> u64 {
    let mut total = 0;
    let mut i = 0;
    while i < count {
        total += base.pow(i);
        i += 1;
    }
    total
}

const fn swap_matrix(m: [[i8; 2]; 2]) -> [[i8; 2]; 2] {
    let mut out = m;
    out[0][1] = m[1][0];
    out[1][0] = m[0][1];
    out
}

const fn wrap(x: u8) -> u8 {
    x.wrapping_add(200).wrapping_mul(3)
}

const fn shadow(n: u32) -> u32 {
    let n = n + 1;
    let total = {
        let n = n * 10;
        n + 1
    };
    total + n
}

const DEEP: Config = deeper(DEFAULT, 2);
const AREA: u32 = area(DEEP);
const KINDS: [char; 3] = [classify(-3), classify(4), classify(7)];
const FOUND: i32 = find_index([5, 8, 13, 21, 34, 55], 21);
const MISSING: i32 = find_index([5, 8, 13, 21, 34, 55], 4);
const SQUARE: u64 = first_square_above(50);
const DIGITS: [u8; 8] = digits(9_081_726);
const GRADES: [u8; 3] = [grade(95), grade(85), grade(10)];
const BITS: u32 = shifted(0b1011);
const POWERS: u64 = power_sum(3, 20);
const MATRIX: [[i8; 2]; 2] = swap_matrix([[1, 2], [3, 4]]);
const WRAPPED: u8 = wrap(100);
const SHADOW: u32 = shadow(4);

fn main() {
    println!("{:?} {}", DEEP, AREA);
    println!("{:?} {} {}", KINDS, FOUND, MISSING);
    println!("{} {:?}", SQUARE, DIGITS);
    println!("{:?} {} {}", GRADES, BITS, POWERS);
    println!("{:?} {} {}", MATRIX, WRAPPED, SHADOW);
    let cells = [0u8; AREA as usize];
    let powers = [1u8; (POWERS % 7) as usize];
    println!("{} {}", cells.len(), powers.len());
}
