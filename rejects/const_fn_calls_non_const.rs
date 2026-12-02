// error: non-const function
fn helper() -> u32 { 3 }
const fn f() -> u32 { helper() }
fn main() { println!("{}", f()); }
