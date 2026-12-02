use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Barrier, Condvar, Mutex, Once, OnceLock, LazyLock};
use std::thread;

static INIT: Once = Once::new();
static CONFIG: OnceLock<String> = OnceLock::new();
static TABLE: LazyLock<Vec<u32>> = LazyLock::new(|| (1..=4).map(|n| n * n).collect());

fn main() {
    let flag = Arc::new(AtomicBool::new(false));
    let worker = flag.clone();
    let handle = thread::spawn(move || {
        let mut spins = 0u64;
        while !worker.load(Ordering::SeqCst) {
            spins += 1;
        }
        spins > 0 || spins == 0
    });
    flag.store(true, Ordering::SeqCst);
    println!("spinner saw the flag: {}", handle.join().unwrap());

    let ready = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..3)
        .map(|_| {
            let ready = ready.clone();
            thread::spawn(move || {
                ready.fetch_add(1, Ordering::SeqCst);
                while ready.load(Ordering::Acquire) < 3 {
                    std::hint::spin_loop();
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    println!("all {} workers met", ready.load(Ordering::SeqCst));

    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let signaller = pair.clone();
    let waiter = thread::spawn(move || {
        let (lock, condvar) = &*signaller;
        let mut started = lock.lock().unwrap();
        while !*started {
            started = condvar.wait(started).unwrap();
        }
        "woken"
    });
    {
        let (lock, condvar) = &*pair;
        *lock.lock().unwrap() = true;
        condvar.notify_all();
    }
    println!("waiter: {}", waiter.join().unwrap());

    let barrier = Arc::new(Barrier::new(4));
    let leaders = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let barrier = barrier.clone();
            let leaders = leaders.clone();
            thread::spawn(move || {
                if barrier.wait().is_leader() {
                    leaders.fetch_add(1, Ordering::SeqCst);
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    println!("leaders: {}", leaders.load(Ordering::SeqCst));

    let counter = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let counter = counter.clone();
            thread::spawn(move || {
                INIT.call_once(|| {
                    counter.fetch_add(1, Ordering::SeqCst);
                });
                CONFIG.get_or_init(|| String::from("configured")).len()
            })
        })
        .collect();
    let lengths: Vec<usize> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("once ran {} time(s), lengths {:?}", counter.load(Ordering::SeqCst), lengths);
    println!("config {:?}, table {:?}", CONFIG.get(), *TABLE);

    let total = Arc::new(Mutex::new(0u64));
    let handles: Vec<_> = (0..4)
        .map(|i| {
            let total = total.clone();
            thread::spawn(move || {
                for step in 0..2500u64 {
                    *total.lock().unwrap() += step % (i + 2);
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    println!("total {}", total.lock().unwrap());
}
