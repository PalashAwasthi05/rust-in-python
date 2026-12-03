use std::fmt::Display;
trait Only { fn o(&self) -> i32; }
impl Only for i32 { fn o(&self) -> i32 { *self } }
fn main() {
    let x = &&5;
    let d: &dyn Display = x;
    let v: Vec<&dyn Display> = vec![&1, &"two", x];
    let r = &7;
    let o: &dyn Only = r;
    println!("{} {} {}", d, v.iter().map(|d| d.to_string()).collect::<String>(), o.o());
}
