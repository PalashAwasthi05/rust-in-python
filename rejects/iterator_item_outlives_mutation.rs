// error: cannot borrow 'text' while 'text' is immutably borrowed
fn main() {
    let mut text = String::from("hello");
    let word = text.split_whitespace().next();
    text.clear();
    println!("{word:?}");
}
