// error: NoDisplay does not implement Display
use std::fmt::Display;
struct NoDisplay;
trait Named {
    fn name(&self) -> impl Display;
}
struct A;
impl Named for A {
    fn name(&self) -> impl Display {
        NoDisplay
    }
}
fn main() {
    println!("{}", A.name());
}
