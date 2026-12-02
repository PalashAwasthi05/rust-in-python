// error: union expressions should have exactly one field
union Bits { number: u32, bytes: [u8; 4] }
fn main() { let bits = Bits { number: 1, bytes: [0; 4] }; let _ = bits; }
