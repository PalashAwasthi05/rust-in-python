use std::collections::HashMap;
fn main() {
    let mut v = vec![1, 2, 3];
    let mut it = v.iter_mut();
    let first = it.next().unwrap();
    *first += 10;
    let it2 = it;
    drop(it2);
    v.push(4);
    println!("{:?}", v);
    let mut it = v.iter_mut();
    let a = it.next().unwrap();
    let b = it.next().unwrap();
    *b = 0;
    *a = 7;
    drop(it);
    v.push(5);
    println!("{:?}", v);
    let mut m = HashMap::new();
    m.insert(1, 2);
    let mut values = m.values_mut();
    if let Some(x) = values.next() { *x = 5; }
    std::mem::drop(values);
    m.insert(3, 4);
    println!("{} {:?}", m.len(), m.get(&1));
}
