fn evens() -> impl Iterator<Item = u32> { (0..).step_by(2) }
fn odds() -> impl Iterator<Item = u32> { (1..).step_by(2).skip(1) }
fn upto() -> impl Iterator<Item = u8> { 0..4 }
fn bumped() -> impl Iterator<Item = u64> { (10..).map(|x| x + 1) }
fn main() {
    println!("{:?}", evens().take(5).collect::<Vec<_>>());
    println!("{:?}", odds().take(3).collect::<Vec<_>>());
    println!("{:?}", upto().collect::<Vec<_>>());
    println!("{:?}", bumped().take(2).collect::<Vec<_>>());
    let total: u32 = evens().take(4).sum();
    println!("{}", total);
}
