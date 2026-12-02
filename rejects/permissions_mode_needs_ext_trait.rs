// error: no method 'mode'
fn main() {
    let m = std::fs::metadata("/tmp").unwrap();
    println!("{}", m.permissions().mode());
}
