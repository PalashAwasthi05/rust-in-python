// error: call to unsafe function 'abs' is unsafe
extern "C" { fn abs(x: i32) -> i32; }
fn main() { println!("{}", abs(-3)); }
