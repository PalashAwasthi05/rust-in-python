// error: expected i32, found u8
fn main() {
    let h = |x, y| x - y;
    let n: u8 = h(9, 4);
    println!("{}", n);
}
