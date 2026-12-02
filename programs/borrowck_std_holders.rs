// Standard library values that hold borrows: lock guards, RefCell guards, the entry API, draining and
// string iterators, and iterators stored in structs, each used within the borrow it holds.
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::hash_map::{self, Entry};
use std::sync::{Mutex, MutexGuard, RwLock};

struct Parser<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl<'a> Parser<'a> {
    fn number(&mut self) -> u32 {
        let mut n = 0;
        while let Some(c) = self.chars.peek().copied() {
            match c.to_digit(10) {
                Some(d) => {
                    n = n * 10 + d;
                    self.chars.next();
                }
                None => break,
            }
        }
        n
    }
}

struct Holder<'a> {
    guard: MutexGuard<'a, Vec<i32>>,
}

struct Walk<'a> {
    items: hash_map::Iter<'a, &'static str, i32>,
}

fn main() {
    let m = Mutex::new(vec![1]);
    {
        let mut g = m.lock().unwrap();
        g.push(2);
    }
    m.lock().unwrap().push(3);
    {
        let mut h = Holder { guard: m.lock().unwrap() };
        h.guard.push(4);
    }
    let g = m.lock().unwrap();
    println!("guard sees {:?}", *g);
    drop(g);
    println!("into_inner {:?}", m.into_inner().unwrap());

    let lock = RwLock::new(10);
    {
        let a = lock.read().unwrap();
        let b = lock.read().unwrap();
        println!("readers {}", *a + *b);
    }
    *lock.write().unwrap() += 1;
    println!("rwlock {}", lock.into_inner().unwrap());

    let cell = RefCell::new(vec![1]);
    cell.borrow_mut().push(2);
    let len = cell.borrow().len();
    {
        let mut b = cell.borrow_mut();
        b.push(len as i32);
    }
    println!("cell {:?}", cell.into_inner());

    let mut counts: HashMap<&str, i32> = HashMap::new();
    for word in ["a", "b", "a"] {
        *counts.entry(word).or_default() += 1;
    }
    let r = counts.entry("c").or_insert(5);
    *r += 1;
    match counts.entry("d") {
        Entry::Occupied(_) => println!("unexpected"),
        Entry::Vacant(slot) => {
            slot.insert(0);
        }
    }
    let total: i32 = Walk { items: counts.iter() }.items.map(|(_, n)| *n).sum();
    counts.clear();
    println!("entries summed to {total}, now {}", counts.len());

    let mut v = vec![1, 2, 3, 4];
    let mut sum = 0;
    for x in v.drain(1..3) {
        sum += x;
    }
    v.push(sum);
    let kept: Vec<i32> = v.drain(..1).collect();
    v.push(0);
    println!("drained {:?} left {:?}", kept, v);

    let mut text = String::from("12+30");
    let total = {
        let mut p = Parser { chars: text.chars().peekable() };
        let a = p.number();
        p.chars.next();
        a + p.number()
    };
    text.push_str(&format!("={total}"));
    let first_line = text.lines().next().map(str::to_string);
    text.clear();
    println!("{:?} {:?}", first_line, text);
}
