// error: cannot borrow .items. (as mutable|while)
use std::collections::HashMap;

fn main() {
    let mut items = vec![(1, "a"), (2, "b")];
    let mut by_key: HashMap<i32, Vec<&(i32, &str)>> = HashMap::new();
    for it in &items {
        by_key.entry(it.0).or_default().push(it);
    }
    items.retain(|it| it.0 > 1);
    println!("{}", by_key.len());
}
