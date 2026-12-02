use std::collections::{HashMap, VecDeque, BinaryHeap};
use std::cmp::Reverse;
use std::fmt::Debug;
use std::hash::Hash;

struct LruCache<K, V> {
    cap: usize,
    map: HashMap<K, V>,
    order: VecDeque<K>,
    hits: u32,
    misses: u32,
}

impl<K: Hash + Eq + Clone + Debug, V: Clone + Debug> LruCache<K, V> {
    fn new(cap: usize) -> Self {
        assert!(cap > 0, "capacity must be positive");
        LruCache { cap, map: HashMap::with_capacity(cap), order: VecDeque::new(), hits: 0, misses: 0 }
    }
    fn touch(&mut self, k: &K) {
        if let Some(pos) = self.order.iter().position(|x| x == k) {
            let key = self.order.remove(pos).unwrap();
            self.order.push_back(key);
        }
    }
    fn get(&mut self, k: &K) -> Option<&V> {
        if self.map.contains_key(k) {
            self.hits += 1;
            self.touch(k);
            self.map.get(k)
        } else {
            self.misses += 1;
            None
        }
    }
    fn put(&mut self, k: K, v: V) -> Option<(K, V)> {
        if self.map.insert(k.clone(), v).is_some() {
            self.touch(&k);
            return None;
        }
        self.order.push_back(k);
        if self.map.len() > self.cap {
            let old = self.order.pop_front()?;
            let val = self.map.remove(&old)?;
            return Some((old, val));
        }
        None
    }
    fn get_or_insert_with<F: FnOnce() -> V>(&mut self, k: K, f: F) -> V {
        if let Some(v) = self.get(&k) { return v.clone(); }
        let v = f();
        self.put(k, v.clone());
        v
    }
    fn keys(&self) -> Vec<&K> { self.order.iter().collect() }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Task { priority: u8, name: String }

struct PriorityQueue<T: Ord> { heap: BinaryHeap<Reverse<T>> }

impl<T: Ord + Debug> PriorityQueue<T> {
    fn new() -> Self { PriorityQueue { heap: BinaryHeap::new() } }
    fn push(&mut self, t: T) { self.heap.push(Reverse(t)); }
    fn pop(&mut self) -> Option<T> { self.heap.pop().map(|Reverse(t)| t) }
    fn peek(&self) -> Option<&T> { self.heap.peek().map(|r| &r.0) }
    fn len(&self) -> usize { self.heap.len() }
}

impl<T: Ord + Debug> Extend<T> for PriorityQueue<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) { for t in iter { self.push(t); } }
}

fn fib_memo(n: u64, cache: &mut LruCache<u64, u64>) -> u64 {
    if n < 2 { return n; }
    if let Some(&v) = cache.get(&n) { return v; }
    let v = fib_memo(n - 1, cache) + fib_memo(n - 2, cache);
    cache.put(n, v);
    v
}

fn main() {
    let mut c: LruCache<&str, i32> = LruCache::new(3);
    for (k, v) in [("a", 1), ("b", 2), ("c", 3)] { c.put(k, v); }
    println!("get a {:?}", c.get(&"a"));
    println!("evicted {:?}", c.put("d", 4));
    println!("get b {:?}", c.get(&"b"));
    println!("keys {:?}", c.keys());
    println!("update c {:?} keys {:?}", c.put("c", 30), c.keys());
    println!("evicted {:?}", c.put("e", 5));
    let v = c.get_or_insert_with("z", || 26);
    let w = c.get_or_insert_with("z", || unreachable!());
    println!("{v} {w} keys {:?} hits {} misses {}", c.keys(), c.hits, c.misses);

    let mut memo = LruCache::new(8);
    println!("fib(60) = {}", fib_memo(60, &mut memo));
    println!("memo keys {:?} hits {} misses {}", memo.keys(), memo.hits, memo.misses);

    let mut pq = PriorityQueue::new();
    pq.extend(vec![
        Task { priority: 3, name: "write docs".into() },
        Task { priority: 1, name: "fix prod".into() },
        Task { priority: 2, name: "review".into() },
        Task { priority: 1, name: "answer pager".into() },
    ]);
    println!("peek {:?} len {}", pq.peek(), pq.len());
    while let Some(t) = pq.pop() { println!("  {} {}", t.priority, t.name); }
    let mut nums: PriorityQueue<i64> = PriorityQueue::new();
    nums.extend([5, -3, 9, 0, -3]);
    let drained: Vec<i64> = std::iter::from_fn(|| nums.pop()).collect();
    println!("{:?}", drained);
    let mut heap: BinaryHeap<(u8, char)> = "hello".chars().map(|ch| (ch as u8 % 7, ch)).collect();
    println!("max {:?} sorted {:?}", heap.peek(), heap.clone().into_sorted_vec());
    heap.retain(|(k, _)| *k != 6);
    println!("{:?}", heap.into_vec().len());
    let r = std::panic::catch_unwind(|| LruCache::<u8, u8>::new(0).cap);
    println!("zero cap panics: {}", r.is_err());
}
