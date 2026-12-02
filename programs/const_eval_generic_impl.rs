struct Stack<const N: usize> { items: [i32; N], len: usize }
impl<const N: usize> Stack<N> {
    const fn new() -> Self { Self { items: [0; N], len: 0 } }
    const fn push(mut self, v: i32) -> Self { self.items[self.len] = v; self.len += 1; self }
    const fn top(&self) -> i32 { self.items[self.len - 1] }
}
const S: Stack<4> = Stack::<4>::new().push(3).push(9);
const TOP: i32 = S.top();
fn main() { let a = [0u8; TOP as usize]; println!("{} {} {}", S.len, TOP, a.len()); }
