// error: evaluation panicked: too big
const fn check(n: u32) -> u32 {
    assert!(n < 10, "too big");
    n
}
const C: u32 = check(12);
fn main() {
    println!("start");
    println!("{}", C);
}
