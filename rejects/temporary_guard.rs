// error: temporary value dropped while borrowed
use std::sync::Mutex;

fn main() {
    let g = Mutex::new(1).lock().unwrap();
    println!("{}", *g);
}
