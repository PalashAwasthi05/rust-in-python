// error: cannot transmute between types of different sizes
fn main() { let value: u64 = unsafe { std::mem::transmute(1u32) }; println!("{}", value); }
