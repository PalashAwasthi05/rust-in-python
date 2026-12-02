// error: attempt to compute `200_u8 \* 2_u8`, which would overflow
struct S(u8);
impl S { const fn twice(&self) -> u8 { self.0 * 2 } }
const N: usize = S(200).twice() as usize;
fn main() { let a = [0; N]; println!("{}", a.len()); }
