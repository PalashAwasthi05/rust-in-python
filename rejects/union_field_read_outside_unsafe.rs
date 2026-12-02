// error: access to union field is unsafe
union Bits { number: u32, bytes: [u8; 4] }
fn main() { let bits = Bits { number: 1 }; println!("{}", bits.number); }
