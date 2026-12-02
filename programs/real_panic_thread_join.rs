use std::sync::{Arc, Mutex};
use std::thread;

fn parse_all(items: Vec<&'static str>) -> Vec<u32> {
    items.into_iter().map(|s| s.parse().expect("each item must be a number")).collect()
}

fn main() {
    let shared = Arc::new(Mutex::new(Vec::new()));
    let batches = vec![vec!["1", "2", "3"], vec!["4", "five", "6"], vec!["7", "8"]];
    let mut handles = Vec::new();
    for (i, batch) in batches.into_iter().enumerate() {
        let shared = Arc::clone(&shared);
        handles.push(thread::spawn(move || {
            let nums = parse_all(batch);
            let sum: u32 = nums.iter().sum();
            shared.lock().unwrap().push((i, sum));
            sum
        }));
    }
    let mut results = Vec::new();
    for (i, h) in handles.into_iter().enumerate() {
        match h.join() {
            Ok(sum) => results.push(format!("batch {i}: sum {sum}")),
            Err(e) => {
                let msg = e.downcast_ref::<String>().cloned().unwrap_or_else(|| "?".into());
                results.push(format!("batch {i}: panicked ({msg})"));
            }
        }
    }
    for r in &results {
        println!("{r}");
    }
    let mut collected = shared.lock().unwrap().clone();
    collected.sort();
    println!("collected {:?}", collected);
    println!("mutex poisoned? {}", shared.is_poisoned());
    let poisoner = Arc::new(Mutex::new(0));
    let p2 = Arc::clone(&poisoner);
    let r = thread::spawn(move || {
        let _g = p2.lock().unwrap();
        panic!("poisoning the lock");
    })
    .join();
    println!("join is_err: {}", r.is_err());
    println!("poisoned: {}", poisoner.is_poisoned());
    match poisoner.lock() {
        Ok(_) => println!("lock ok"),
        Err(e) => {
            let msg = e.to_string();
            println!("lock error: {} / inner {}", msg, *e.into_inner())
        }
    }
    let h = thread::Builder::new().name("worker-7".into()).spawn(|| {
        let name = thread::current().name().map(String::from);
        let v: Vec<i32> = Vec::new();
        println!("in {:?}", name);
        v[0]
    }).unwrap();
    let value = h.join().unwrap();
    println!("unreachable {value}");
}
