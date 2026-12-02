// error: cannot borrow 'data' while 'data' is mutably borrowed
fn main() {
    let mut data = vec![1, 2, 3];
    let mut iter = data.iter_mut();
    let first = iter.next().unwrap();
    data.push(5);
    *first += 1;
}
