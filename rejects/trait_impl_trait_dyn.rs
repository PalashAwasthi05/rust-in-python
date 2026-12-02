// error: is not dyn-compatible
trait Generator {
    fn values(&self) -> impl Iterator<Item = u32>;
}
struct Counter(u32);
impl Generator for Counter {
    fn values(&self) -> impl Iterator<Item = u32> {
        0..self.0
    }
}
fn main() {
    let g: Box<dyn Generator> = Box::new(Counter(3));
    println!("{}", g.values().count());
}
