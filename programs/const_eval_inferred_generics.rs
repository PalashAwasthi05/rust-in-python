const fn isqrt(n: u64) -> u64 {
    let mut x = n; let mut y = (x + 1) / 2;
    while y < x { x = y; y = (x + n / x) / 2; }
    x
}
const fn table<const N: usize>() -> [(u64, bool); N] {
    let mut t = [(0, false); N];
    let mut i = 0;
    while i < N {
        let r = isqrt(i as u64);
        t[i] = (r, r * r == i as u64);
        i += 1;
    }
    t
}
const T: [(u64, bool); 20] = table();
const SQUARES: usize = {
    let mut c = 0; let mut i = 0;
    while i < T.len() { if T[i].1 { c += 1; } i += 1; }
    c
};
fn main() {
    let marks = [b'#'; SQUARES];
    println!("{} {:?}", SQUARES, &T[14..18]);
    println!("{}", String::from_utf8(marks.to_vec()).unwrap());
}
