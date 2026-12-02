use std::collections::{HashMap, VecDeque};
use std::fmt::Display;
use std::hash::Hash;

struct LruCache<K, V> { cap: usize, map: HashMap<K, V>, order: VecDeque<K>, hits: u64, misses: u64 }

impl<K: Hash + Eq + Clone + Display, V: Clone> LruCache<K, V> {
    fn new(cap: usize) -> Self {
        assert!(cap > 0, "capacity must be positive");
        LruCache { cap, map: HashMap::with_capacity(cap), order: VecDeque::with_capacity(cap), hits: 0, misses: 0 }
    }
    fn touch(&mut self, key: &K) {
        if let Some(pos) = self.order.iter().position(|k| k == key) {
            let k = self.order.remove(pos).unwrap();
            self.order.push_back(k);
        }
    }
    fn get(&mut self, key: &K) -> Option<V> {
        if self.map.contains_key(key) {
            self.hits += 1;
            self.touch(key);
            self.map.get(key).cloned()
        } else {
            self.misses += 1;
            None
        }
    }
    fn put(&mut self, key: K, val: V) -> Option<(K, V)> {
        if let Some(slot) = self.map.get_mut(&key) {
            *slot = val;
            self.touch(&key);
            return None;
        }
        let evicted = if self.map.len() == self.cap {
            let old = self.order.pop_front().expect("non-empty");
            let v = self.map.remove(&old).unwrap();
            Some((old, v))
        } else { None };
        self.order.push_back(key.clone());
        self.map.insert(key, val);
        evicted
    }
    fn keys(&self) -> String { self.order.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(",") }
    fn get_or_compute(&mut self, key: K, f: impl FnOnce(&K) -> V) -> V {
        match self.get(&key) {
            Some(v) => v,
            None => { let v = f(&key); self.put(key, v.clone()); v }
        }
    }
}

fn slow_square(n: &u64) -> u64 { (0..*n).map(|_| *n).sum() }

fn main() {
    let mut c: LruCache<&str, i32> = LruCache::new(3);
    for (k, v) in [("a", 1), ("b", 2), ("c", 3)] { c.put(k, v); }
    println!("keys [{}]", c.keys());
    println!("get a = {:?}", c.get(&"a"));
    println!("put d evicts {:?}", c.put("d", 4));
    println!("keys [{}]", c.keys());
    println!("get b = {:?}", c.get(&"b"));
    println!("put c=30 evicts {:?}", c.put("c", 30));
    println!("keys [{}] get c = {:?}", c.keys(), c.get(&"c"));
    println!("put e evicts {:?}", c.put("e", 5));
    println!("hits {} misses {}", c.hits, c.misses);

    let mut memo: LruCache<u64, u64> = LruCache::new(4);
    let requests = [3u64, 5, 3, 7, 9, 3, 11, 5, 3, 12, 7];
    let mut results = Vec::new();
    for r in requests { results.push(memo.get_or_compute(r, slow_square)); }
    println!("{:?}", results);
    println!("hits {} misses {} ratio {:.1}%", memo.hits, memo.misses, 100.0 * memo.hits as f64 / (memo.hits + memo.misses) as f64);
    println!("resident [{}]", memo.keys());

    let mut dq: VecDeque<i32> = (1..=5).collect();
    dq.rotate_left(2);
    println!("{:?}", dq);
    dq.push_front(0);
    dq.retain(|&x| x != 4);
    println!("{:?} front={:?} back={:?} len={}", dq, dq.front(), dq.back(), dq.len());
    let (a, b) = dq.as_slices();
    println!("slices total {}", a.len() + b.len());
    dq.make_contiguous().sort();
    println!("{:?} contains 3: {} binary_search(5): {:?}", dq, dq.contains(&3), dq.binary_search(&5));
    let drained: Vec<i32> = dq.drain(1..3).collect();
    println!("drained {:?} left {:?}", drained, dq);
    let mut cache: LruCache<String, Vec<u8>> = LruCache::new(2);
    cache.put("x".to_owned(), vec![1]);
    cache.put("y".to_owned(), vec![2, 2]);
    let ev = cache.put("z".to_owned(), vec![3, 3, 3]);
    println!("{:?} [{}]", ev, cache.keys());
    let r = std::panic::catch_unwind(|| LruCache::<u8, u8>::new(0).cap);
    println!("zero cap panics: {}", r.is_err());
}
