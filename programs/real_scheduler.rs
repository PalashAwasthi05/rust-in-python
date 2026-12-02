use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Job {
    due: Duration,
    id: u32,
    name: String,
    period: Option<Duration>,
}

struct Scheduler {
    now: Duration,
    queue: BinaryHeap<Reverse<Job>>,
    runs: HashMap<u32, u32>,
}

impl Scheduler {
    fn add(&mut self, id: u32, name: &str, delay: Duration, period: Option<Duration>) {
        self.queue.push(Reverse(Job { due: self.now + delay, id, name: name.to_string(), period }));
    }

    fn advance(&mut self, by: Duration) -> Vec<String> {
        let target = self.now + by;
        let mut fired = vec![];
        while let Some(Reverse(job)) = self.queue.peek() {
            if job.due > target { break; }
            let Reverse(mut job) = self.queue.pop().unwrap();
            self.now = job.due;
            *self.runs.entry(job.id).or_insert(0) += 1;
            fired.push(format!("t={:?} {}#{}", self.now, job.name, self.runs[&job.id]));
            if let Some(p) = job.period {
                job.due += p;
                self.queue.push(Reverse(job));
            }
        }
        self.now = target;
        fired
    }
}

struct TokenBucket {
    capacity: u32,
    tokens: f64,
    rate_per_sec: f64,
    last: Duration,
}

impl TokenBucket {
    fn try_take(&mut self, now: Duration) -> Result<(), Duration> {
        let elapsed = now.saturating_sub(self.last);
        self.last = now;
        self.tokens = (self.tokens + elapsed.as_secs_f64() * self.rate_per_sec).min(self.capacity as f64);
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            Ok(())
        } else {
            Err(Duration::from_secs_f64((1.0 - self.tokens) / self.rate_per_sec))
        }
    }
}

fn main() {
    let mut s = Scheduler { now: Duration::ZERO, queue: BinaryHeap::new(), runs: HashMap::new() };
    s.add(1, "heartbeat", Duration::from_millis(250), Some(Duration::from_millis(500)));
    s.add(2, "backup", Duration::from_secs(2), None);
    s.add(3, "metrics", Duration::from_micros(1500), Some(Duration::new(1, 5)));
    for step in [Duration::from_millis(300), Duration::from_secs(1), Duration::from_millis(1700)] {
        println!("advance {:?}:", step);
        for f in s.advance(step) { println!("  {f}"); }
    }
    println!("now {:?} pending {}", s.now, s.queue.len());
    let mut ids: Vec<_> = s.runs.iter().map(|(k, v)| (*k, *v)).collect();
    ids.sort();
    println!("runs {:?}", ids);

    let mut bucket = TokenBucket { capacity: 3, tokens: 3.0, rate_per_sec: 2.0, last: Duration::ZERO };
    let mut t = Duration::ZERO;
    for i in 0..8 {
        match bucket.try_take(t) {
            Ok(()) => println!("req {i} at {:?}: ok ({:.2} left)", t, bucket.tokens),
            Err(wait) => println!("req {i} at {:?}: throttled, retry in {:?}", t, wait),
        }
        t += Duration::from_millis(150);
    }

    let a = Duration::new(5, 300_000_000);
    let b = Duration::from_millis(1750);
    println!("{:?} {:?} {:?} {:?}", a + b, a - b, a * 3, a / 4);
    println!("{:?} {:?}", a.checked_sub(Duration::from_secs(10)), b.checked_add(Duration::MAX));
    println!("{:?} {:?}", a.saturating_sub(Duration::from_secs(9)), a.mul_f64(1.5));
    println!("{} {} {} {}", a.as_secs(), a.subsec_millis(), a.as_millis(), b.as_secs_f32());
    println!("{:.2?} {:.0?} {:>10?}| {:<12.1?}|", Duration::from_nanos(1_234_567), Duration::from_micros(999_999), Duration::from_millis(5), a);
    println!("{:?} {:?} {:?}", Duration::from_nanos(1), Duration::from_nanos(1_000_001), Duration::from_secs(3600));
    let mut durs = vec![Duration::from_millis(30), Duration::from_micros(5), Duration::from_secs(1)];
    durs.sort();
    let total: Duration = durs.iter().sum();
    println!("{:?} total {:?} max {:?}", durs, total, durs.iter().max());
    println!("{}", Duration::from_secs(90).as_secs() / 60);
    println!("{:?}", Duration::try_from_secs_f64(-1.0).is_err());
    println!("{:?}", Duration::from_secs_f64(0.000_000_5));
    println!("{:?}", Duration::from_millis(2500).div_f64(2.0));
    println!("{:?}", b.abs_diff(a));
}
