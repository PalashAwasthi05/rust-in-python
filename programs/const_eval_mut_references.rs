const fn bump(x: &mut u32, by: u32) { *x += by; }
const fn total() -> u32 { let mut t = 0; bump(&mut t, 5); bump(&mut t, 7); t }
const fn swap_pair(p: &mut (u8, u8)) { let t = p.0; p.0 = p.1; p.1 = t; }
const P: (u8, u8) = { let mut p = (1, 2); swap_pair(&mut p); p };
const T: u32 = total();
fn main() { let a = [0; T as usize]; println!("{} {:?} {}", T, P, a.len()); }
