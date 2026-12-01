// error: cannot use `for` loop in constant functions
const fn sum(n: u32) -> u32 {
    let mut total = 0;
    for i in 0..n {
        total += i;
    }
    total
}
fn main() {
    println!("start");
    println!("{}", sum(4));
}
