// error: this arithmetic operation will overflow: attempt to compute 255 \+ 1 as u8
fn main() {
    let a: u8 = 255;
    let b = a + 1;
    println!("{}", b);
}
