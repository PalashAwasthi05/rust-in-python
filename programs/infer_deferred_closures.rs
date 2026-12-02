use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

fn group<K, V, I, F>(items: I, key: F) -> Vec<(K, Vec<V>)>
where
    I: IntoIterator<Item = V>,
    F: Fn(&V) -> K,
    K: Hash + Eq + Ord + Clone,
    V: Debug,
{
    let mut groups: HashMap<K, Vec<V>> = HashMap::new();
    for item in items {
        groups.entry(key(&item)).or_insert_with(Vec::new).push(item);
    }
    let mut sorted: Vec<_> = groups.into_iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    sorted
}

trait Producer { type Out; fn make(&self) -> Self::Out; }
struct Bytes;
impl Producer for Bytes {
    type Out = Vec<u8>;
    fn make(&self) -> Vec<u8> { vec![1, 2, 3] }
}

fn widened<P>(producer: &P) -> u64
where
    P: Producer,
    P::Out: IntoIterator,
    <P::Out as IntoIterator>::Item: Into<u64>,
{
    producer.make().into_iter().map(Into::into).sum()
}

fn longest<'a>(a: &'a str, b: &'a str) -> impl std::fmt::Display + 'a { if a.len() > b.len() { a } else { b } }

fn parse_all(items: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> { items.iter().map(|s| s.parse()).collect() }

fn main() {
    println!("{:?}", group(vec!["apple", "avocado", "banana", "cherry", "blue"], |s| s.chars().next().unwrap()));
    println!("{}", widened(&Bytes));
    println!("{}", longest("ab", "abc"));
    println!("{:?} {}", parse_all(&["1", "2"]), parse_all(&["1", "x"]).is_err());
}
