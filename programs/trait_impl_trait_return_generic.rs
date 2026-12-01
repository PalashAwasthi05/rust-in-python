use std::collections::HashMap;
use std::fmt::Debug;

trait Container {
    type Item: Copy + Debug;
    fn items(&self) -> impl Iterator<Item = Self::Item> + '_;
    fn first(&self) -> Option<Self::Item> {
        self.items().next()
    }
    fn pairs(&self) -> impl Iterator<Item = (usize, Self::Item)> + '_ {
        self.items().enumerate()
    }
}

trait Transform<T> {
    fn apply<F: Fn(T) -> T>(&self, f: F) -> impl Iterator<Item = T>;
}

struct Stack {
    v: Vec<i64>,
}

struct Letters<'a> {
    text: &'a str,
}

struct Table {
    m: HashMap<u8, char>,
}

impl Container for Stack {
    type Item = i64;
    fn items(&self) -> impl Iterator<Item = i64> + '_ {
        self.v.iter().rev().copied()
    }
}

impl<'a> Container for Letters<'a> {
    type Item = char;
    fn items(&self) -> impl Iterator<Item = char> + '_ {
        self.text.chars().filter(|c| c.is_alphabetic())
    }
    fn pairs(&self) -> impl Iterator<Item = (usize, char)> + '_ {
        self.items().enumerate().skip(1).step_by(2)
    }
}

impl Container for Table {
    type Item = u8;
    fn items(&self) -> impl Iterator<Item = u8> + '_ {
        let mut keys: Vec<u8> = self.m.keys().copied().collect();
        keys.sort();
        keys.into_iter()
    }
}

impl Transform<i64> for Stack {
    fn apply<F: Fn(i64) -> i64>(&self, f: F) -> impl Iterator<Item = i64> {
        self.v.clone().into_iter().map(f)
    }
}

fn summary<C: Container>(c: &C) -> String {
    let all: Vec<C::Item> = c.items().collect();
    let pairs: Vec<_> = c.pairs().map(|(i, x)| format!("{i}:{x:?}")).collect();
    format!("{:?} first={:?} pairs={}", all, c.first(), pairs.join(","))
}

fn count_where<C, P>(c: &C, p: P) -> usize
where
    C: Container,
    P: Fn(&C::Item) -> bool,
{
    c.items().filter(|x| p(x)).count()
}

fn transformed<T: Transform<i64>>(t: &T) -> Vec<i64> {
    t.apply(|x| x * x - 1).collect()
}

fn main() {
    let s = Stack { v: vec![5, -2, 9] };
    let l = Letters { text: "a1b2 c-d" };
    let mut m = HashMap::new();
    m.insert(7, 'x');
    m.insert(2, 'y');
    m.insert(4, 'z');
    let t = Table { m };
    println!("{}", summary(&s));
    println!("{}", summary(&l));
    println!("{}", summary(&t));
    println!("{}", count_where(&s, |x| *x > 0));
    println!("{}", count_where(&l, |c| *c > 'b'));
    println!("{:?}", transformed(&s));
    let total: i64 = s.items().zip(s.apply(|x| x + 1)).map(|(a, b)| a * b).sum();
    println!("{total}");
    let upper: String = l.items().map(|c| c.to_ascii_uppercase()).collect();
    println!("{upper}");
    std::process::exit(t.items().map(i32::from).sum::<i32>());
}
