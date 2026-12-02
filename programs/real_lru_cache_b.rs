use std::collections::{HashMap, VecDeque};
use std::fmt::Debug;
use std::hash::Hash;

struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, V>,
    order: VecDeque<K>,
    hits: u64,
    misses: u64,
    evictions: Vec<K>,
}

impl<K: Hash + Eq + Clone + Debug, V: Debug> LruCache<K, V> {
    fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "capacity must be positive");
        LruCache { capacity, map: HashMap::with_capacity(capacity), order: VecDeque::new(), hits: 0, misses: 0, evictions: vec![] }
    }

    fn touch(&mut self, key: &K) {
        if let Some(pos) = self.order.iter().position(|k| k == key) {
            let k = self.order.remove(pos).unwrap();
            self.order.push_back(k);
        }
    }

    fn get(&mut self, key: &K) -> Option<&V> {
        if self.map.contains_key(key) {
            self.hits += 1;
            self.touch(key);
            self.map.get(key)
        } else {
            self.misses += 1;
            None
        }
    }

    fn put(&mut self, key: K, value: V) -> Option<V> {
        if let Some(old) = self.map.insert(key.clone(), value) {
            self.touch(&key);
            return Some(old);
        }
        self.order.push_back(key);
        if self.order.len() > self.capacity {
            if let Some(evicted) = self.order.pop_front() {
                self.map.remove(&evicted);
                self.evictions.push(evicted);
            }
        }
        None
    }

    fn get_or_insert_with<F: FnOnce() -> V>(&mut self, key: K, f: F) -> &V {
        if !self.map.contains_key(&key) {
            self.misses += 1;
            let v = f();
            self.put(key.clone(), v);
        } else {
            self.hits += 1;
            self.touch(&key);
        }
        &self.map[&key]
    }

    fn keys_lru_order(&self) -> Vec<&K> {
        self.order.iter().collect()
    }
}

fn collatz_len(mut n: u64) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}

fn main() {
    let mut cache: LruCache<&str, i32> = LruCache::new(3);
    println!("{:?}", cache.put("a", 1));
    cache.put("b", 2);
    cache.put("c", 3);
    println!("get a = {:?}", cache.get(&"a"));
    cache.put("d", 4);
    println!("get b = {:?}", cache.get(&"b"));
    println!("replace c: {:?}", cache.put("c", 30));
    cache.put("e", 5);
    println!("order {:?} evicted {:?}", cache.keys_lru_order(), cache.evictions);
    println!("hits {} misses {}", cache.hits, cache.misses);

    let mut memo: LruCache<u64, u32> = LruCache::new(16);
    let queries: Vec<u64> = (1..40).map(|i| (i * 7919) % 50 + 1).collect();
    let mut total = 0u64;
    for &q in &queries {
        total += *memo.get_or_insert_with(q, || collatz_len(q)) as u64;
    }
    println!("total {total} hits {} misses {} evictions {}", memo.hits, memo.misses, memo.evictions.len());
    let mut first_evicted: Vec<_> = memo.evictions.iter().take(5).collect();
    first_evicted.sort();
    println!("{first_evicted:?}");
    let ratio = memo.hits as f64 / (memo.hits + memo.misses) as f64;
    println!("hit ratio {:.1}%", ratio * 100.0);
    let mut dq: VecDeque<i32> = (1..=5).collect();
    dq.rotate_left(2);
    dq.push_front(0);
    let (a, b) = dq.as_slices();
    println!("{:?} {} {:?} {:?} {:?}", dq, a.len() + b.len(), dq.front(), dq.back(), dq.iter().rev().take(2).collect::<Vec<_>>());
    dq.retain(|x| x % 2 == 1);
    dq.make_contiguous().sort();
    println!("{:?} {:?} {:?}", dq, dq.binary_search(&3), dq.range(1..).collect::<Vec<_>>());
    let caught = std::panic::catch_unwind(|| LruCache::<u8, u8>::new(0).capacity);
    println!("zero capacity panics: {}", caught.is_err());
}
