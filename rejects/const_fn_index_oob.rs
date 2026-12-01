// error: index out of bounds: the length is 3 but the index is 5
const fn pick(i: usize) -> u32 {
    let a = [1, 2, 3];
    a[i]
}
const P: u32 = pick(5);
fn main() {
    println!("start");
    println!("{}", P);
}
