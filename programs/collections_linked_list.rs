use std::collections::LinkedList;
use std::collections::linked_list;

fn main() {
    let mut list: LinkedList<i32> = LinkedList::new();
    println!("{:?} {} {}", list, list.len(), list.is_empty());
    list.push_back(2);
    list.push_back(3);
    list.push_front(1);
    println!("{:?} len={} front={:?} back={:?}", list, list.len(), list.front(), list.back());
    if let Some(first) = list.front_mut() {
        *first *= 10;
    }
    if let Some(last) = list.back_mut() {
        *last += 100;
    }
    println!("{list:?}");
    for value in list.iter_mut() {
        *value += 1;
    }
    let doubled: Vec<i32> = list.iter().map(|v| v * 2).collect();
    println!("{doubled:?} contains 3? {} contains 11? {}", list.contains(&3), list.contains(&11));

    let mut other: LinkedList<i32> = (20..23).collect();
    list.append(&mut other);
    println!("{list:?} other={other:?} {}", other.is_empty());
    let tail = list.split_off(3);
    println!("head={list:?} tail={tail:?}");

    list.extend(vec![7, 8]);
    println!("{:?} {:?}", list.pop_front(), list.pop_back());
    let copy = list.clone();
    println!("equal={} {:?}", copy == list, copy);
    let total: i32 = copy.into_iter().sum();
    println!("total={total}");

    let mut words: linked_list::LinkedList<String> = LinkedList::from([String::from("b"), String::from("c")]);
    words.push_front(String::from("a"));
    for word in &words {
        print!("{word} ");
    }
    println!();
    let joined: Vec<String> = words.into_iter().rev().collect();
    println!("{joined:?}");

    list.clear();
    println!("{:?} {:?} {}", list.pop_back(), list.front(), list.len());
    let empty: LinkedList<u8> = LinkedList::default();
    println!("{:?} {}", empty, empty == LinkedList::new());
    let mut a: LinkedList<i32> = vec![1, 2].into_iter().collect();
    let b = LinkedList::from([1, 3]);
    println!("{}", a < b);
    a.split_off(5);
}
