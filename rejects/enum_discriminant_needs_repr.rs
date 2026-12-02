// error: repr\(inttype\)
#[derive(Debug)]
enum Rank { Low = 3, High(u8) }
fn main() {
    println!("{:?}", Rank::Low);
}
