// error: cannot assign to 'a' while 'a' is mutably borrowed
fn main() {
    let mut a = 1;
    let arr = [&mut a];
    a = 5;
    *arr[0] += 1;
}
