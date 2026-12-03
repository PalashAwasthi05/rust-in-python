// error: does not implement
trait Only { fn o(&self) -> i32; }
impl Only for i32 { fn o(&self) -> i32 { *self } }
fn main() { let x = &&5; let o: &dyn Only = x; println!("{}", o.o()); }
