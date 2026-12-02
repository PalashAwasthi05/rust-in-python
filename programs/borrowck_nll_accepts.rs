// Programs the borrow checker accepts because each borrow ends at its last use, two-phase borrows let
// arguments read the receiver, and a reference is returned only from a borrow taken after the mutation.
use std::collections::HashMap;

fn get_default<'m>(map: &'m mut HashMap<i32, String>, key: i32) -> &'m mut String {
    if !map.contains_key(&key) {
        map.insert(key, String::new());
    }
    map.get_mut(&key).unwrap()
}

fn first_or_panic(v: &mut Vec<i32>) -> &mut i32 {
    match v.first_mut() {
        Some(x) => x,
        None => panic!("empty"),
    }
}

fn first_or_zero(v: &mut Vec<i32>) -> i32 {
    if let Some(x) = v.first() {
        return *x;
    }
    v.push(0);
    0
}

fn ensure(v: &mut Vec<i32>) -> &mut i32 {
    if v.is_empty() {
        v.push(0);
    }
    &mut v[0]
}

struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

fn main() {
    let mut v = vec![1usize];
    v.push(v.len());
    v.insert(0, v[1]);
    println!("{:?}", v);

    let mut s = String::from("ab");
    s.insert(s.len(), 'c');
    println!("{s}");

    let mut m = HashMap::new();
    get_default(&mut m, 1).push('a');
    get_default(&mut m, 1).push('b');
    println!("{:?}", m);

    let mut w = vec![5];
    *first_or_panic(&mut w) += 1;
    let mut empty = vec![];
    println!("{} {}", first_or_zero(&mut empty), first_or_zero(&mut empty));
    *ensure(&mut w) += 1;
    *ensure(&mut empty) += 7;
    println!("{:?} {:?}", w, empty);

    let mut list = Node { value: 1, next: Some(Box::new(Node { value: 2, next: None })) };
    let mut cur = &mut list;
    while let Some(ref mut next) = cur.next {
        next.value += 10;
        cur = next;
    }
    cur.value += 100;
    println!("{} {}", list.value, list.next.unwrap().value);

    let mut nums = vec![1, 2, 3];
    if let Some((head, rest)) = nums.split_first_mut() {
        *head += rest.len() as i32;
    }
    let max = *nums.iter().max().unwrap();
    nums.retain(|&n| n != max);
    let mut it = nums.iter();
    println!("{:?}", it.next());
    nums.push(9);
    println!("{:?}", nums);

    let mut count = 0;
    let mut bump = || count += 1;
    bump();
    bump();
    println!("{count}");
}
