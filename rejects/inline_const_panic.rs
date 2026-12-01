// error: evaluation panicked: nope
const fn fail() -> u32 {
    panic!("nope")
}
fn main() {
    println!("start");
    let x = const { fail() };
    println!("{}", x);
}
