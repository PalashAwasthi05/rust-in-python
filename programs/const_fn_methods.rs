struct P { x: i32 }
impl P {
    const fn new(x: i32) -> P { P { x } }
    const fn get(&self) -> i32 { self.x }
}
const fn sat(a: u32) -> u32 { if a > u32::MAX - 5 { u32::MAX } else { a + 5 } }
const fn opt(n: u32) -> Option<u32> { if n > 3 { Some(n) } else { None } }
const fn unwrap_or_zero(n: u32) -> u32 { match opt(n) { Some(v) => v, None => 0 } }
const X: i32 = P::new(4).get();
const S: u32 = sat(4_294_967_293);
const O: u32 = unwrap_or_zero(7) + unwrap_or_zero(1);
const NEG: i32 = { let mut v = i32::MIN + 1; v -= 0; -v };
fn main() {
    let arr = [0u8; sat(1) as usize];
    println!("{} {} {} {} {}", X, S, O, NEG, arr.len());
}
