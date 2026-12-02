const NAMES: [&str; 3] = ["alpha", "be", "gamma"];
const fn longest(xs: &[&str]) -> usize {
    let mut m = 0; let mut i = 0;
    while i < xs.len() { if xs[i].len() > m { m = xs[i].len(); } i += 1; }
    m
}
const W: usize = longest(&NAMES);
const fn eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() { return false; }
    let mut i = 0;
    while i < a.len() { if a[i] != b[i] { return false; } i += 1; }
    true
}
const FOUND: bool = eq(NAMES[1], "be");
fn main() { for n in NAMES { println!("[{:>w$}]", n, w = W); } println!("{}", FOUND); }
