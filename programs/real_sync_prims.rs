use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Condvar, Mutex, OnceLock, RwLock};
use std::thread;

struct BoundedQueue<T> {
    items: Mutex<VecDeque<T>>,
    not_empty: Condvar,
    not_full: Condvar,
    cap: usize,
}

impl<T> BoundedQueue<T> {
    fn new(cap: usize) -> Self {
        BoundedQueue { items: Mutex::new(VecDeque::new()), not_empty: Condvar::new(), not_full: Condvar::new(), cap }
    }
    fn put(&self, t: T) {
        let mut q = self.items.lock().unwrap();
        while q.len() >= self.cap {
            q = self.not_full.wait(q).unwrap();
        }
        q.push_back(t);
        self.not_empty.notify_one();
    }
    fn take(&self) -> T {
        let mut q = self.not_empty.wait_while(self.items.lock().unwrap(), |q| q.is_empty()).unwrap();
        let t = q.pop_front().unwrap();
        self.not_full.notify_one();
        t
    }
}

#[derive(Debug)]
struct Config { workers: usize, label: String }

static CONFIG: OnceLock<Config> = OnceLock::new();
static CALLS: AtomicUsize = AtomicUsize::new(0);

fn config() -> &'static Config {
    CONFIG.get_or_init(|| {
        CALLS.fetch_add(1, Ordering::SeqCst);
        Config { workers: 3, label: "prod".to_string() }
    })
}

struct Cache {
    map: RwLock<HashMap<u64, u64>>,
    hits: AtomicUsize,
    misses: AtomicUsize,
}

impl Cache {
    fn get(&self, n: u64) -> u64 {
        if let Some(v) = self.map.read().unwrap().get(&n) {
            self.hits.fetch_add(1, Ordering::Relaxed);
            return *v;
        }
        self.misses.fetch_add(1, Ordering::Relaxed);
        let v = (1..=n).product::<u64>() % 1_000_007;
        self.map.write().unwrap().insert(n, v);
        v
    }
}

fn main() {
    println!("config before: {:?}", CONFIG.get());
    let cfg = config();
    let again = config();
    println!("{:?} same={} init calls={}", cfg, std::ptr::eq(cfg, again), CALLS.load(Ordering::SeqCst));
    println!("set again: {:?}", CONFIG.set(Config { workers: 1, label: "x".into() }).map_err(|c| c.label));

    let q = Arc::new(BoundedQueue::new(2));
    let consumed = Arc::new(Mutex::new(Vec::new()));
    let mut hs = vec![];
    for p in 0..2 {
        let q = Arc::clone(&q);
        hs.push(thread::spawn(move || {
            for i in 0..5 { q.put(p * 100 + i); }
        }));
    }
    let consumers: Vec<_> = (0..cfg.workers).map(|_| {
        let q = Arc::clone(&q);
        let out = Arc::clone(&consumed);
        thread::spawn(move || loop {
            let v: i32 = q.take();
            if v < 0 { break; }
            out.lock().unwrap().push(v);
        })
    }).collect();
    for h in hs { h.join().unwrap(); }
    for _ in 0..cfg.workers { q.put(-1); }
    for c in consumers { c.join().unwrap(); }
    let mut got = consumed.lock().unwrap().clone();
    got.sort();
    println!("consumed {} items: {:?}", got.len(), got);

    let cache = Arc::new(Cache { map: RwLock::new(HashMap::new()), hits: AtomicUsize::new(0), misses: AtomicUsize::new(0) });
    let results: Vec<Vec<u64>> = (0..3).map(|t| {
        let c = Arc::clone(&cache);
        thread::spawn(move || (0..6).map(|i| c.get(10 + (i + t) % 4)).collect())
    }).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect();
    println!("{:?}", results);
    let total = cache.hits.load(Ordering::Relaxed) + cache.misses.load(Ordering::Relaxed);
    let mut keys: Vec<_> = cache.map.read().unwrap().keys().copied().collect();
    keys.sort_unstable();
    println!("lookups={} cached keys={:?}", total, keys);

    let barrier = Arc::new(Barrier::new(4));
    let phase = Arc::new(AtomicUsize::new(0));
    let leaders = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..4).map(|_| {
        let b = Arc::clone(&barrier);
        let ph = Arc::clone(&phase);
        let ld = Arc::clone(&leaders);
        thread::spawn(move || {
            ph.fetch_add(1, Ordering::SeqCst);
            let r = b.wait();
            if r.is_leader() { ld.fetch_add(1, Ordering::SeqCst); }
            ph.load(Ordering::SeqCst)
        })
    }).collect();
    let seen: Vec<usize> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("after barrier all saw {:?}, leaders={}", seen, leaders.load(Ordering::SeqCst));

    let flag = Arc::new(AtomicBool::new(false));
    let counter = Arc::new(Mutex::new(0u32));
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..250 { *counter.lock().unwrap() += 1; }
                flag.store(true, Ordering::Release);
            });
        }
    });
    let prev = CALLS.swap(99, Ordering::SeqCst);
    let cas = CALLS.compare_exchange(99, 5, Ordering::SeqCst, Ordering::SeqCst);
    let cas_fail = CALLS.compare_exchange(99, 6, Ordering::SeqCst, Ordering::SeqCst);
    println!("counter={} flag={} prev={} cas={:?} fail={:?}", *counter.lock().unwrap(), flag.load(Ordering::Acquire), prev, cas, cas_fail);
    let m = Mutex::new(vec![1]);
    m.lock().unwrap().push(2);
    let inner = m.into_inner().unwrap();
    println!("{:?} max={}", inner, CALLS.fetch_max(17, Ordering::SeqCst));
    println!("{:?}", Mutex::new(3));
    println!("{:?}", Arc::new(RwLock::new("rw")));
}
