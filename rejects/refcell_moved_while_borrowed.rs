// error: cannot move 'c' while 'c' is immutably borrowed
use std::cell::RefCell;

fn main() {
    let c = RefCell::new(1);
    let b = c.borrow();
    let d = c;
    println!("{} {:?}", *b, d);
}
