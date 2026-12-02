use std::collections::HashMap;
use std::hash::Hash;

#[derive(PartialEq, Debug, Clone)]
struct Shoe {
    size: u32,
    style: String,
}

fn shoes_in_size(shoes: Vec<Shoe>, shoe_size: u32) -> Vec<Shoe> {
    shoes.into_iter().filter(|s| s.size == shoe_size).collect()
}

struct Cacher<F, K, V>
where
    F: Fn(K) -> V,
{
    calculation: F,
    values: HashMap<K, V>,
    calls: usize,
}

impl<F, K, V> Cacher<F, K, V>
where
    F: Fn(K) -> V,
    K: Eq + Hash + Copy,
    V: Clone,
{
    fn new(calculation: F) -> Self {
        Cacher { calculation, values: HashMap::new(), calls: 0 }
    }

    fn value(&mut self, arg: K) -> V {
        if let Some(v) = self.values.get(&arg) {
            return v.clone();
        }
        self.calls += 1;
        let v = (self.calculation)(arg);
        self.values.insert(arg, v.clone());
        v
    }
}

#[derive(Debug, PartialEq, Copy, Clone)]
enum ShirtColor {
    Red,
    Blue,
}

struct Inventory {
    shirts: Vec<ShirtColor>,
}

impl Inventory {
    fn giveaway(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
        user_preference.unwrap_or_else(|| self.most_stocked())
    }

    fn most_stocked(&self) -> ShirtColor {
        let reds = self.shirts.iter().filter(|c| **c == ShirtColor::Red).count();
        if reds > self.shirts.len() - reds { ShirtColor::Red } else { ShirtColor::Blue }
    }
}

struct Counter {
    count: u32,
}

impl Iterator for Counter {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}

fn main() {
    let store = Inventory { shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue] };
    println!("{:?} {:?}", store.giveaway(Some(ShirtColor::Red)), store.giveaway(None));
    let shoes = vec![
        Shoe { size: 10, style: String::from("sneaker") },
        Shoe { size: 13, style: String::from("sandal") },
        Shoe { size: 10, style: String::from("boot") },
    ];
    println!("{:?}", shoes_in_size(shoes.clone(), 10));
    let mut by_size: Vec<Shoe> = shoes;
    by_size.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.style.cmp(&b.style)));
    println!("{:?}", by_size.iter().map(|s| s.style.as_str()).collect::<Vec<_>>());
    let mut expensive = Cacher::new(|n: u64| {
        let mut acc = 0u64;
        for i in 0..=n {
            acc = acc.wrapping_mul(31).wrapping_add(i);
        }
        acc
    });
    for n in [10, 20, 10, 30, 20, 10] {
        print!("{} ", expensive.value(n));
    }
    println!("| calls = {}", expensive.calls);
    let mut lengths = Cacher::new(|s: &str| s.len());
    println!("{} {} {}", lengths.value("abc"), lengths.value("hello"), lengths.value("abc"));
    let mut list = vec![1, 2, 3];
    let mut borrows_mutably = || list.push(7);
    borrows_mutably();
    println!("After calling closure: {list:?}");
    let sum: u32 = Counter { count: 0 }
        .zip(Counter { count: 0 }.skip(1))
        .map(|(a, b)| a * b)
        .filter(|x| x % 3 == 0)
        .sum();
    println!("sum = {sum}");
    let add5 = make_adder(5);
    let times_then_add = compose(|x: i32| x * 3, add5);
    println!("{}", times_then_add(4));
    let funcs: Vec<Box<dyn Fn(i32) -> i32>> = vec![Box::new(|x| x + 1), Box::new(|x| x * x), Box::new(make_adder(-10))];
    println!("{:?}", funcs.iter().map(|f| f(7)).collect::<Vec<_>>());
    let v1: Vec<i32> = vec![1, 2, 3];
    let v2: Vec<_> = v1.iter().map(|x| x + 1).collect();
    println!("{v2:?}");
    let mut counter = 0;
    let mut inc = || {
        counter += 2;
        counter
    };
    let a = inc();
    let b = inc();
    println!("{a} {b} {counter}");
    let words = ["apple", "bob", "kayak", "rust", "level"];
    let palindromes: Vec<&&str> = words.iter().filter(|w| w.chars().rev().eq(w.chars())).collect();
    println!("{palindromes:?}");
    let chunks: Vec<String> = (1..=10).collect::<Vec<_>>().chunks(3).map(|c| format!("{c:?}")).collect();
    println!("{}", chunks.join(" "));
    let (evens, odds): (Vec<i32>, Vec<i32>) = (1..=10).partition(|n| n % 2 == 0);
    println!("{evens:?} {odds:?}");
    let maxw = words.iter().copied().max_by_key(|w| w.len()).unwrap();
    let minw = words.iter().copied().min_by(|a, b| a.len().cmp(&b.len()).then(b.cmp(a))).unwrap();
    println!("{maxw} {minw}");
    let running: Vec<i32> = [3, 1, 4, 1, 5, 9].iter().scan(0, |acc, &x| { *acc += x; Some(*acc) }).collect();
    println!("{running:?}");
    let pos = running.iter().rposition(|&x| x < 10);
    println!("{pos:?} {:?}", running.iter().rev().skip_while(|&&x| x > 10).next());
}
