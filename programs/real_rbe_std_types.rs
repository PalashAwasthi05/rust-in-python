use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

#[derive(Debug, Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

#[allow(dead_code)]
struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

fn origin() -> Point {
    Point { x: 0.0, y: 0.0 }
}

fn boxed_origin() -> Box<Point> {
    Box::new(Point { x: 0.0, y: 0.0 })
}

fn checked_division(dividend: i32, divisor: i32) -> Option<i32> {
    if divisor == 0 { None } else { Some(dividend / divisor) }
}

fn try_division(dividend: i32, divisor: i32) {
    match checked_division(dividend, divisor) {
        None => println!("{} / {} failed!", dividend, divisor),
        Some(quotient) => println!("{} / {} = {}", dividend, divisor, quotient),
    }
}

fn call(number: &str) -> &str {
    match number {
        "798-1364" => "We're sorry, the call cannot be completed as dialed. Please hang up and try again.",
        "645-7689" => "Hello, this is Mr. Awesome's Pizza. My name is Fred. What can I get for you today?",
        _ => "Hi! Who is this again?",
    }
}

fn main() {
    let point: Point = origin();
    let rectangle = Rectangle { top_left: origin(), bottom_right: Point { x: 3.0, y: -4.0 } };
    let boxed_rectangle: Box<Rectangle> = Box::new(Rectangle { top_left: origin(), bottom_right: Point { x: 3.0, y: -4.0 } });
    let boxed_point: Box<Point> = Box::new(origin());
    let box_in_a_box: Box<Box<Point>> = Box::new(boxed_origin());
    println!("Point occupies {} bytes on the stack", std::mem::size_of_val(&point));
    println!("Rectangle occupies {} bytes on the stack", std::mem::size_of_val(&rectangle));
    println!("Boxed point occupies {} bytes on the stack", std::mem::size_of_val(&boxed_point));
    println!("Boxed rectangle occupies {} bytes on the stack", std::mem::size_of_val(&boxed_rectangle));
    println!("Boxed box occupies {} bytes on the stack", std::mem::size_of_val(&box_in_a_box));
    let unboxed_point: Point = *boxed_point;
    println!("Unboxed point occupies {} bytes on the stack {:?}", std::mem::size_of_val(&unboxed_point), unboxed_point.x + box_in_a_box.y);
    let collected_iterator: Vec<i32> = (0..10).collect();
    let mut xs = vec![1i32, 2, 3];
    xs.push(4);
    let popped = xs.pop();
    println!("Vector: {:?} len {} second {} pop {:?}", xs, xs.len(), xs[1], popped);
    for (i, x) in xs.iter().enumerate() {
        print!("{}:{} ", i, x);
    }
    for x in xs.iter_mut() {
        *x *= 3;
    }
    println!("{:?} {:?}", xs, collected_iterator);
    let pangram: &'static str = "the quick brown fox jumps over the lazy dog";
    let mut words: Vec<&str> = pangram.split_whitespace().rev().collect();
    println!("Words in reverse: {}", words.join(" "));
    words.sort();
    words.dedup();
    let mut chars: Vec<char> = pangram.chars().collect();
    chars.sort();
    chars.dedup();
    let mut string = String::new();
    for c in chars {
        string.push(c);
        string.push_str(", ");
    }
    let chars_to_trim: &[char] = &[' ', ','];
    let trimmed_str: &str = string.trim_matches(chars_to_trim);
    println!("Used characters: {}", trimmed_str);
    let alice = String::from("I like dogs");
    let bob: String = alice.replace("dog", "cat");
    println!("Alice says: {} / Bob says: {}", alice, bob);
    let byte_escape = "I'm writing \x52\x75\x73\x74!";
    let unicode_codepoint = "\u{211D}";
    let raw_str = r"Escapes don't work here: \x3F \u{211D}";
    let quotes = r#"And then I said: "There is no escape!""#;
    let bytestring: &[u8; 21] = b"this is a byte string";
    println!("{byte_escape} {unicode_codepoint} {raw_str} {quotes} {:?}", &bytestring[..4]);
    if let Ok(my_str) = std::str::from_utf8(b"\xe3\x81\x82") {
        println!("And the same as text: '{}' {:?}", my_str, my_str.chars().next().map(|c| c as u32));
    }
    try_division(4, 2);
    try_division(1, 0);
    let optional_float = Some(0f32);
    println!("{:?} unwraps to {:?}", optional_float, optional_float.unwrap());
    let mut contacts = HashMap::new();
    contacts.insert("Daniel", "798-1364");
    contacts.insert("Ashley", "645-7689");
    contacts.insert("Katie", "435-8291");
    contacts.insert("Robert", "956-1745");
    match contacts.get(&"Daniel") {
        Some(&number) => println!("Calling Daniel: {}", call(number)),
        _ => println!("Don't have Daniel's number."),
    }
    contacts.insert("Daniel", "164-6743");
    match contacts.get(&"Ashley") {
        Some(&number) => println!("Calling Ashley: {}", call(number)),
        _ => println!("Don't have Ashley's number."),
    }
    contacts.remove(&"Ashley");
    let mut sorted: Vec<_> = contacts.iter().collect();
    sorted.sort();
    for (contact, &number) in sorted {
        println!("Calling {}: {}", contact, call(number));
    }
    let mut a: HashSet<i32> = vec![1i32, 2, 3].into_iter().collect();
    let mut b: HashSet<i32> = vec![2i32, 3, 4].into_iter().collect();
    assert!(a.insert(4));
    assert!(a.contains(&4));
    println!("insert 4 again: {}", b.insert(4));
    b.insert(5);
    let mut u: Vec<_> = a.union(&b).collect();
    u.sort();
    let mut d: Vec<_> = a.difference(&b).collect();
    d.sort();
    let mut i: Vec<_> = a.intersection(&b).collect();
    i.sort();
    let mut s: Vec<_> = a.symmetric_difference(&b).collect();
    s.sort();
    println!("Union: {:?} Difference: {:?} Intersection: {:?} Symmetric: {:?}", u, d, i, s);
    let rc_examples = "Rc examples".to_string();
    {
        let rc_a: Rc<String> = Rc::new(rc_examples);
        println!("Reference Count of rc_a: {}", Rc::strong_count(&rc_a));
        {
            let rc_b: Rc<String> = Rc::clone(&rc_a);
            println!("Reference Count of rc_b: {}", Rc::strong_count(&rc_b));
            println!("rc_a and rc_b are equal: {}", rc_a.eq(&rc_b));
            println!("Length of the value inside rc_a: {} {}", rc_a.len(), Rc::ptr_eq(&rc_a, &rc_b));
        }
        println!("Reference Count of rc_a: {}", Rc::strong_count(&rc_a));
        let owned = Rc::try_unwrap(rc_a).unwrap();
        println!("unwrapped {owned:?}");
    }
    let apple = Arc::new("the same apple");
    let mut handles = vec![];
    for i in 0..5 {
        let apple = Arc::clone(&apple);
        handles.push(thread::spawn(move || format!("{i}:{:?}", apple)));
    }
    let outs: Vec<String> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("{} strong={}", outs.join(" "), Arc::strong_count(&apple));
}
