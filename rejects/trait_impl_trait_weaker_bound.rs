// error: does not implement Clone
use std::fmt::Display;
trait Named {
    fn name(&self) -> impl Display + Clone;
}
struct A;
impl Named for A {
    fn name(&self) -> impl Display {
        "a"
    }
}
fn main() {
    println!("{}", A.name());
}
