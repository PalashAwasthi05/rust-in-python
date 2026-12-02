// error: expected alloc::string::String, found std::num::ParseIntError
fn main() {
    let items = ["1"];
    let parsed: Result<Vec<i32>, String> = items.iter().map(|s| s.parse()).collect();
    println!("{:?}", parsed);
}
