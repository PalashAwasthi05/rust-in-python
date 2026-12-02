#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(u32);
impl Meters {
    const fn add(self, o: Meters) -> Meters { Meters(self.0 + o.0) }
}
const A: Meters = Meters(5).add(Meters(7));
struct Buf<const N: usize>([u8; N]);
fn main() {
    let b = Buf::<{ A.0 as usize }>([0; 12]);
    println!("{:?} {}", A, b.0.len());
}
