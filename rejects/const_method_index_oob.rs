// error: index out of bounds: the length is 3 but the index is 5
struct W(u32);
impl W { const fn get(&self, i: usize) -> u32 { let a = [1, 2, 3]; a[i] + self.0 } }
const X: u32 = W(1).get(5);
fn main() { println!("{}", X); }
