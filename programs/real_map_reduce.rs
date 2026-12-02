use std::collections::BTreeMap;
use std::sync::mpsc;
use std::thread;

const TEXT: &str = "the quick brown fox jumps over the lazy dog
the dog barks and the fox runs
a lazy afternoon for a quick brown dog
foxes and dogs are not the same animal
over and over the story repeats itself
quick thinking saves the day for the fox";

fn word_counts(lines: &[&str]) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for line in lines {
        for w in line.split_whitespace() {
            *m.entry(w.to_lowercase()).or_insert(0) += 1;
        }
    }
    m
}

fn main() {
    let lines: Vec<&str> = TEXT.lines().collect();
    let chunks: Vec<&[&str]> = lines.chunks(2).collect();
    let partials: Vec<BTreeMap<String, usize>> = thread::scope(|s| {
        let handles: Vec<_> = chunks.iter().map(|c| s.spawn(move || word_counts(c))).collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut total: BTreeMap<String, usize> = BTreeMap::new();
    for p in &partials {
        for (w, n) in p { *total.entry(w.clone()).or_default() += n; }
    }
    let mut top: Vec<(&String, &usize)> = total.iter().collect();
    top.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (w, n) in top.iter().take(6) { println!("{w:<10}{n:>3}"); }
    println!("distinct {} partial sizes {:?}", total.len(), partials.iter().map(|p| p.len()).collect::<Vec<_>>());

    let (tx, rx) = mpsc::channel::<(usize, u64)>();
    let mut handles = Vec::new();
    for id in 0..4 {
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            let start = id * 2500 + 1;
            let sum: u64 = (start..start + 2500).filter(|n| n % 3 == 0 || n % 5 == 0).map(|n| n as u64).sum();
            tx.send((id, sum)).unwrap();
            id * 10
        }));
    }
    drop(tx);
    let mut results: Vec<(usize, u64)> = rx.iter().collect();
    results.sort();
    println!("{:?}", results);
    println!("grand total {}", results.iter().map(|r| r.1).sum::<u64>());
    let rets: Vec<usize> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("returns {:?}", rets);

    let (stx, srx) = mpsc::sync_channel::<String>(1);
    let producer = thread::spawn(move || {
        for i in 0..5 {
            stx.send(format!("msg-{i}")).unwrap();
        }
        "producer done"
    });
    let received: Vec<String> = srx.iter().collect();
    println!("{:?} {}", received, producer.join().unwrap());

    let (tx2, rx2) = mpsc::channel::<i32>();
    drop(tx2);
    println!("recv on closed: {:?}", rx2.recv());
    println!("try_recv: {:?}", rx2.try_recv());
    let (tx3, rx3) = mpsc::channel::<i32>();
    println!("try_recv empty: {:?}", rx3.try_recv());
    drop(rx3);
    println!("send to closed: {:?}", tx3.send(9));

    let data = vec![1u32, 2, 3, 4, 5, 6, 7, 8];
    let mut squares = vec![0u32; data.len()];
    thread::scope(|s| {
        for (src, dst) in data.chunks(3).zip(squares.chunks_mut(3)) {
            s.spawn(move || {
                for (d, x) in dst.iter_mut().zip(src) { *d = x * x; }
            });
        }
    });
    println!("{:?}", squares);
    let h = thread::Builder::new().name("worker-7".into()).spawn(|| {
        thread::current().name().map(|s| s.to_string())
    }).unwrap();
    println!("{:?}", h.join().unwrap());
    let panicked = thread::spawn(|| { if true { panic!("boom in thread") } 1 }).join();
    println!("join err: {}", panicked.is_err());
}
