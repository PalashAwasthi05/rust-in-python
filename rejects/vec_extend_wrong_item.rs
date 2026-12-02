// error: does not implement std::iter::Extend
fn main() {
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend(vec!["x"]);
    println!("{:?}", bytes);
}
