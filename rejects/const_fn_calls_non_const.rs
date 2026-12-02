// error: cannot call non-const function 'helper' in constant functions
fn helper() -> u32 {
    3
}
const fn uses(n: u32) -> u32 {
    let mut i = 0;
    while i < n {
        i += 1;
    }
    i + helper()
}
fn main() {
    println!("start");
    println!("{}", uses(2));
}
