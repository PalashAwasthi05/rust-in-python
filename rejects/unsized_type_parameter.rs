// error: cannot be known at compilation time
trait Greeter { fn greet(&self) -> String; }
struct English;
impl Greeter for English { fn greet(&self) -> String { "hello".into() } }
fn greet_static<G: Greeter>(g: &G) -> String { g.greet() }
fn main() {
    let boxed: Box<dyn Greeter> = Box::new(English);
    println!("{}", greet_static(&*boxed));
}
