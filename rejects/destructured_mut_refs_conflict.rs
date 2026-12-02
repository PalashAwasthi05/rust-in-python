// error: cannot read 'x' while 'x' is mutably borrowed
fn main() {
    let mut x = 1;
    let mut y = 2;
    let (a, b) = (&mut x, &mut y);
    x += 1;
    *a += 1;
    *b += 1;
}
