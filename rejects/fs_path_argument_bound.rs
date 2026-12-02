// error: AsRef
fn main() {
    let text = std::fs::read_to_string(5).unwrap();
    println!("{}", text);
}
