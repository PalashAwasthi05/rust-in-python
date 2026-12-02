// error: cannot borrow 's' while 's' is immutably borrowed
use std::collections::HashMap;

fn main() {
    let mut s = String::from("x");
    let mut map: HashMap<i32, Vec<&str>> = HashMap::new();
    map.entry(1).or_insert_with(Vec::new).push(&s);
    s.push('a');
    println!("{}", map.len());
}
