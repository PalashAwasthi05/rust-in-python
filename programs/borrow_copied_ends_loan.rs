use std::collections::HashMap;

fn main() {
    let values = vec![1, 2, 3];
    let mut peekable = values.iter().peekable();
    let peeked = peekable.peek().copied();
    let next = peekable.next().copied();
    println!("{peeked:?} {next:?} {:?}", peekable.peek());

    let words = vec![String::from("alpha"), String::from("beta")];
    let mut cursor = words.iter().peekable();
    let first = cursor.peek().cloned();
    cursor.next();
    let second = cursor.next().cloned();
    println!("{first:?} {second:?}");

    let mut numbers = vec![10, 20];
    let head = numbers.first().copied();
    numbers.push(30);
    let tail = numbers.last().cloned();
    numbers.push(40);
    println!("{head:?} {tail:?} {numbers:?}");

    let mut counts: HashMap<&str, i32> = HashMap::new();
    counts.insert("a", 1);
    let old = counts.get("a").copied();
    counts.insert("a", old.unwrap_or(0) + 1);
    let current = counts.get_mut("a").map(|value| *value);
    counts.insert("b", 5);
    println!("{old:?} {current:?} {}", counts["a"] + counts["b"]);

    let mut slots = [1u8, 2, 3];
    let picked = slots.iter_mut().next().map(|slot| *slot);
    slots[0] = 9;
    let parsed: Result<&u8, ()> = Ok(&slots[1]);
    let copied = parsed.copied();
    slots[1] = 7;
    println!("{picked:?} {copied:?} {slots:?}");
}
