fn main() {
    let mut data = vec![1, 2, 3];
    let mut iter = data.iter_mut();
    let first = iter.next().unwrap();
    let second = iter.next().unwrap();
    *first += 10;
    *second += 20;
    data.push(4);
    println!("{data:?}");

    let mut text = String::from("hello world");
    let count = text.split_whitespace().count();
    let first_word = text.split_whitespace().next().map(|word| word.len());
    text.push_str("!");
    println!("{count} {first_word:?} {text}");

    let words = vec![String::from("a"), String::from("bb")];
    let mut cursor = words.iter();
    let a = cursor.next();
    let b = cursor.next();
    drop(cursor);
    println!("{a:?} {b:?}");

    let mut numbers = vec![5, 6];
    let last = numbers.iter().rev().next().copied();
    numbers.clear();
    println!("{last:?} {numbers:?}");
}
