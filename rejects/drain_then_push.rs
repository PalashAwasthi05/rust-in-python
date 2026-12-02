// error: cannot borrow 'v' while 'v' is mutably borrowed
fn main() {
    let mut v = vec![1, 2, 3];
    let d = v.drain(..1);
    v.push(4);
    println!("{:?}", d.collect::<Vec<_>>());
}
