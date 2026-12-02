// error: dereference of raw pointer is unsafe
fn main() { let x = 5; let p = &x as *const i32; println!("{}", *p); }
