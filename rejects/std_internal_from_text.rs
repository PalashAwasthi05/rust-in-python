// error: no method named `from_text` found
fn main() {
    let a = std::fmt::Arguments::from_text(String::from("x"));
    println!("{}", a);
}
