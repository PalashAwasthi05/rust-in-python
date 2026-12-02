use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() -> (usize, u64) + Send + 'static>;

enum Msg { Run(usize, Job), Shutdown }

struct Pool { workers: Vec<(usize, Option<JoinHandle<usize>>)>, tx: Sender<Msg> }

impl Pool {
    fn new(n: usize, results: Sender<(usize, usize, u64)>) -> Pool {
        let (tx, rx) = mpsc::channel::<Msg>();
        let rx: Arc<Mutex<Receiver<Msg>>> = Arc::new(Mutex::new(rx));
        let workers = (0..n).map(|id| {
            let rx = Arc::clone(&rx);
            let results = results.clone();
            let h = thread::spawn(move || {
                let mut done = 0;
                loop {
                    let msg = rx.lock().unwrap().recv();
                    match msg {
                        Ok(Msg::Run(job_id, job)) => {
                            let (_, v) = job();
                            results.send((job_id, id, v)).unwrap();
                            done += 1;
                        }
                        Ok(Msg::Shutdown) | Err(_) => break,
                    }
                }
                done
            });
            (id, Some(h))
        }).collect();
        Pool { workers, tx }
    }
    fn execute<F>(&self, job_id: usize, f: F) where F: FnOnce() -> (usize, u64) + Send + 'static {
        self.tx.send(Msg::Run(job_id, Box::new(f))).expect("pool closed");
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        for _ in &self.workers { self.tx.send(Msg::Shutdown).unwrap(); }
        let mut total = 0;
        for (id, h) in &mut self.workers {
            if let Some(h) = h.take() {
                let n = h.join().unwrap();
                total += n;
                let _ = id;
            }
        }
        println!("pool shut down, {} jobs run by {} workers", total, self.workers.len());
    }
}

fn collatz_len(mut n: u64) -> u64 {
    let mut steps = 0;
    while n != 1 { n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 }; steps += 1; }
    steps
}

fn main() {
    let (rtx, rrx) = mpsc::channel();
    {
        let pool = Pool::new(3, rtx.clone());
        for j in 0..8 {
            let start = j as u64 * 25 + 1;
            pool.execute(j, move || {
                let best = (start..start + 25).map(collatz_len).max().unwrap();
                (j, best)
            });
        }
    }
    drop(rtx);
    let mut results: Vec<(usize, usize, u64)> = rrx.iter().collect();
    results.sort_by_key(|r| r.0);
    for (job, _worker, v) in &results { println!("job {job}: longest chain {v}"); }
    let workers_used: std::collections::BTreeSet<usize> = results.iter().map(|r| r.1).collect();
    println!("results {} workers seen <= 3: {}", results.len(), workers_used.len() <= 3);

    let shared = Arc::new(Mutex::new(Vec::new()));
    let handles: Vec<JoinHandle<()>> = (0..4).map(|i| {
        let s = Arc::clone(&shared);
        thread::spawn(move || {
            for k in 0..3 { s.lock().unwrap().push(i * 10 + k); }
        })
    }).collect();
    for h in handles { h.join().unwrap(); }
    let mut v = Arc::try_unwrap(shared).unwrap().into_inner().unwrap();
    v.sort_unstable();
    println!("{:?}", v);

    let poisoned = Arc::new(Mutex::new(0));
    let p2 = Arc::clone(&poisoned);
    let r = thread::spawn(move || { let _g = p2.lock().unwrap(); panic!("worker died"); }).join();
    println!("join is_err {} poisoned {}", r.is_err(), poisoned.is_poisoned());
    let val = match poisoned.lock() { Ok(g) => *g, Err(e) => { let g = e.into_inner(); *g + 100 } };
    println!("recovered {}", val);
    let (tx, rx) = mpsc::channel::<String>();
    let senders: Vec<_> = ["x", "y", "z"].iter().map(|s| { let tx = tx.clone(); let s = s.to_string(); thread::spawn(move || tx.send(s.repeat(2)).unwrap()) }).collect();
    drop(tx);
    for s in senders { s.join().unwrap(); }
    let mut got: Vec<String> = rx.into_iter().collect();
    got.sort();
    println!("{:?} available_parallelism ok: {}", got, thread::available_parallelism().map(|n| n.get() > 0).unwrap_or(true));
}
