// error: no method named `get_range` found
fn main() {
    let v = vec![1, 2, 3];
    let r = v.get_range(0..2);
    println!("{:?}", r);
}
