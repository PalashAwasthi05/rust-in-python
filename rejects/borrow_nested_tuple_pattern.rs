// error: cannot (read|borrow) 'z' while 'z' is mutably borrowed
fn main() {
    let mut x = 1;
    let y = 2;
    let mut z = 3;
    let ((a, b), c) = ((&mut x, &y), &mut z);
    println!("{}", z);
    *c += 1;
    *a += *b;
}
