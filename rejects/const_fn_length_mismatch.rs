// error: expected|mismatched|\[u8; 4\]
const fn size() -> usize { 4 }
fn main() { let a: [u8; size()] = [0; 3]; println!("{}", a.len()); }
