const fn size() -> usize { 3 * 4 }
struct Buf { data: [u8; size()], used: usize }
impl Buf { const CAP: usize = size(); fn new() -> Self { Buf { data: [0; size()], used: 0 } } }
fn main() { let b = Buf::new(); println!("{} {} {}", b.data.len(), Buf::CAP, b.used); }
