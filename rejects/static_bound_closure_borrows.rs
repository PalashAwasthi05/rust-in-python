// error: reference does not live for 'static
fn run<F: FnOnce() + 'static>(f: F) { f() }
fn main() { let s = String::from("x"); run(|| println!("{s}")); }
