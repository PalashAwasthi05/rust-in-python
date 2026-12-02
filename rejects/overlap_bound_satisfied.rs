// error: conflicting implementations
trait Name {
    fn name(&self) -> i32;
}
impl Name for i32 {
    fn name(&self) -> i32 {
        1
    }
}
impl<X: Name> Name for Vec<X> {
    fn name(&self) -> i32 {
        2
    }
}
impl Name for Vec<i32> {
    fn name(&self) -> i32 {
        3
    }
}

fn main() {}
