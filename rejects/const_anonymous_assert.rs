// error: evaluation panicked: too small
const SIZE: usize = 1;
const _: () = assert!(SIZE > 2, "too small");
fn main() { println!("ok"); }
