// error: cannot borrow 'v' while 'v' is mutably borrowed
fn main() {
    let mut v = vec![1, 2, 3];
    let mut it = v.iter_mut();
    let first = it.next().unwrap();
    drop(it);
    v.push(4);
    *first = 7;
}
