// error: cannot borrow 'v' while 'v' is immutably borrowed
fn main() {
    let mut v = vec![1];
    let get = || &v[0];
    let first = get();
    v.push(1);
    println!("{}", first);
}
