// error: temporary value dropped while borrowed
fn main() {
    let s: &i32 = vec![1, 2].iter().max().unwrap();
    println!("{}", s);
}
