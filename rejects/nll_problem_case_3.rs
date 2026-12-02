// error: cannot borrow '\*m' while '\*m' is
use std::collections::HashMap;

fn get_default<'m>(m: &'m mut HashMap<i32, String>, key: i32) -> &'m mut String {
    match m.get_mut(&key) {
        Some(value) => value,
        None => {
            m.insert(key, String::new());
            m.get_mut(&key).unwrap()
        }
    }
}

fn main() {
    let mut m = HashMap::new();
    get_default(&mut m, 1).push('a');
}
