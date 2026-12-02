// error: is not dyn-compatible
trait Fetch {
    async fn fetch(&self) -> u32;
}

struct One;
impl Fetch for One {
    async fn fetch(&self) -> u32 { 1 }
}

fn main() {
    let items: Vec<Box<dyn Fetch>> = vec![Box::new(One)];
    println!("{}", items.len());
}
