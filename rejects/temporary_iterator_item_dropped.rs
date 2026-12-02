// error: temporary value dropped while borrowed
fn main() {
    let first = String::from("a b").split(' ').next().unwrap();
    println!("{first}");
}
