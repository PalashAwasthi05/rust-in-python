// error: cannot read 'value' while 'value' is mutably borrowed
enum Slot<'a> { Full(&'a mut i32), Empty }
fn main() {
    let mut value = 1;
    let slot = Slot::Full(&mut value);
    value += 1;
    if let Slot::Full(r) = slot { *r += 1; }
}
