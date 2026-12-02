// error: attempt to divide `i32::MIN` by -1, which would overflow
fn main() {
    let x = i32::MIN / -1;
    println!("{}", x);
}
