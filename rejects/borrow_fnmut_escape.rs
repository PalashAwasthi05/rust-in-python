// error: captured variable cannot escape FnMut closure body
fn main() {
    let mut v = vec![1];
    let mut get = || &mut v[0];
    let r = get();
    *r += 1;
}
