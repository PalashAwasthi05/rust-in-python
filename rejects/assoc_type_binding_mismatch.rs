// error: expected u32, found i64
trait Source {
    type Iter: Iterator<Item = u32>;
    fn items(&self) -> Self::Iter;
}
struct Numbers;
impl Source for Numbers {
    type Iter = std::vec::IntoIter<i64>;
    fn items(&self) -> Self::Iter { vec![1].into_iter() }
}
fn main() {
    let _ = Numbers.items();
}
