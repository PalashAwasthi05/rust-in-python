// error: conflicting implementations
trait Name {
    fn name(&self) -> i32;
}
impl<X: ?Sized> Name for &X {
    fn name(&self) -> i32 {
        1
    }
}
impl Name for &str {
    fn name(&self) -> i32 {
        2
    }
}

fn main() {}
