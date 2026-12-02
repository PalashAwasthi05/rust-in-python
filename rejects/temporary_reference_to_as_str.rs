// error: temporary value dropped while borrowed
fn main() {
    let r = &String::from("x").as_str();
    println!("{}", r);
}
