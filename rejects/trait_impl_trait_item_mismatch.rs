// error: expected u32, found u64
trait Generator {
    fn values(&self) -> impl Iterator<Item = u32>;
}
struct Counter(u64);
impl Generator for Counter {
    fn values(&self) -> impl Iterator<Item = u64> {
        0..self.0
    }
}
fn main() {
    println!("{}", Counter(3).values().count());
}
