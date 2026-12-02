#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

const fn make_point(x: i32, y: i32) -> Point {
    Point { x, y }
}

const fn manhattan(p: Point) -> i32 {
    let dx = if p.x < 0 { -p.x } else { p.x };
    let dy = if p.y < 0 { -p.y } else { p.y };
    dx + dy
}

const fn squares<const N: usize>() -> [u32; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = (i * i) as u32;
        i += 1;
    }
    out
}

const fn array_sum(values: [u32; 5]) -> u32 {
    let mut total = 0;
    let mut i = 0;
    while i < values.len() {
        total += values[i];
        i += 1;
    }
    total
}

const fn min_max(values: [i32; 4]) -> (i32, i32) {
    let mut lo = values[0];
    let mut hi = values[0];
    let mut i = 1;
    while i < 4 {
        if values[i] < lo {
            lo = values[i];
        }
        if values[i] > hi {
            hi = values[i];
        }
        i += 1;
    }
    (lo, hi)
}

const fn swap_pair(pair: (u8, u8)) -> (u8, u8) {
    let (a, b) = pair;
    (b, a)
}

const ORIGIN: Point = make_point(0, 0);
const DISTANCE: i32 = manhattan(make_point(-3, 4));
const SQUARES: [u32; 5] = squares::<5>();
const TOTAL: u32 = array_sum(SQUARES);
const RANGE: (i32, i32) = min_max([4, -2, 9, 1]);
const SPREAD: i32 = RANGE.1 - RANGE.0;
const X_OF: i32 = make_point(7, 8).x;
const SECOND: u32 = squares::<4>()[2];
static SWAPPED: (u8, u8) = swap_pair((1, 2));

fn main() {
    println!("{:?} {}", ORIGIN, DISTANCE);
    println!("{:?} {}", SQUARES, TOTAL);
    println!("{:?} {}", RANGE, SPREAD);
    println!("{} {} {:?}", X_OF, SECOND, SWAPPED);
    let grid = [[0u8; SPREAD as usize]; X_OF as usize];
    println!("{}x{}", grid.len(), grid[0].len());
}
