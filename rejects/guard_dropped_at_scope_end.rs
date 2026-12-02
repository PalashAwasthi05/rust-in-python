// error: cannot move 'm' while 'm' is immutably borrowed
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(1);
    let g = m.lock().unwrap();
    println!("{}", *g);
    let v = m.into_inner().unwrap();
    println!("{v}");
}
