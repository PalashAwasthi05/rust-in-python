// error: cannot borrow 'm' while 'm' is mutably borrowed
use std::collections::HashMap;

fn main() {
    let mut m: HashMap<i32, i32> = HashMap::new();
    let r = m.entry(1).or_default();
    m.clear();
    *r += 1;
}
