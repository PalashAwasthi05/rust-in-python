// error: attempt to negate `i32::MIN`, which would overflow
fn main() {
    let x = -i32::MIN;
    println!("{}", x);
}
