use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Decision { Allow, Deny { retry_after: Duration } }

struct SlidingWindow { window: Duration, limit: usize, hits: VecDeque<Duration> }

impl SlidingWindow {
    fn check(&mut self, now: Duration) -> Decision {
        while let Some(&front) = self.hits.front() {
            if now.saturating_sub(front) >= self.window { self.hits.pop_front(); } else { break; }
        }
        if self.hits.len() < self.limit {
            self.hits.push_back(now);
            Decision::Allow
        } else {
            let oldest = *self.hits.front().unwrap();
            Decision::Deny { retry_after: (oldest + self.window) - now }
        }
    }
}

struct Backoff { base: Duration, factor: u32, max: Duration, attempt: u32 }

impl Iterator for Backoff {
    type Item = Duration;
    fn next(&mut self) -> Option<Duration> {
        if self.attempt >= 6 { return None; }
        let d = self.base.checked_mul(self.factor.pow(self.attempt)).unwrap_or(self.max).min(self.max);
        self.attempt += 1;
        Some(d)
    }
}

struct Stats { allowed: u32, denied: u32, total_wait: Duration }

impl fmt::Display for Stats {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let rate = self.allowed as f64 / (self.allowed + self.denied).max(1) as f64;
        write!(f, "allowed={} denied={} rate={:.1}% wait={:?}", self.allowed, self.denied, rate * 100.0, self.total_wait)
    }
}

fn main() {
    let mut limiters: BTreeMap<&str, SlidingWindow> = BTreeMap::new();
    let mut stats: BTreeMap<&str, Stats> = BTreeMap::new();
    let requests: Vec<(u64, &str)> = vec![
        (0, "alice"), (100, "alice"), (150, "bob"), (200, "alice"), (250, "alice"), (900, "alice"),
        (1000, "alice"), (1001, "bob"), (1100, "alice"), (1150, "alice"), (2050, "alice"), (2051, "carol"),
    ];
    for (ms, user) in &requests {
        let now = Duration::from_millis(*ms);
        let lim = limiters.entry(user).or_insert_with(|| SlidingWindow { window: Duration::from_secs(1), limit: 3, hits: VecDeque::new() });
        let d = lim.check(now);
        let st = stats.entry(user).or_insert(Stats { allowed: 0, denied: 0, total_wait: Duration::ZERO });
        match d {
            Decision::Allow => st.allowed += 1,
            Decision::Deny { retry_after } => { st.denied += 1; st.total_wait += retry_after; }
        }
        println!("{:>6?} {:<6} {:?}", now, user, d);
    }
    for (u, s) in &stats { println!("{u}: {s}"); }

    let schedule: Vec<Duration> = Backoff { base: Duration::from_millis(50), factor: 3, max: Duration::from_secs(5), attempt: 0 }.collect();
    println!("{:?}", schedule);
    let cumulative: Vec<String> = schedule.iter().scan(Duration::ZERO, |acc, d| { *acc += *d; Some(format!("{:.1?}", acc)) }).collect();
    println!("{}", cumulative.join(" -> "));
    let total: Duration = schedule.iter().sum();
    println!("total {:?} = {}ms = {:.3}s, avg {:?}", total, total.as_millis(), total.as_secs_f64(), total / schedule.len() as u32);
    let jittered: Vec<Duration> = schedule.iter().enumerate().map(|(i, d)| d.mul_f32(1.0 + (i as f32) * 0.1)).collect();
    println!("{:?}", jittered);
    let budget = Duration::from_millis(1500);
    let fits = schedule.iter().scan(Duration::ZERO, |acc, d| { *acc += *d; Some(*acc) }).take_while(|t| *t <= budget).count();
    println!("{} retries fit in {:?}", fits, budget);
    println!("{:?} {:?} {:?}", Duration::from_secs(1).checked_div(0), Duration::MAX.checked_add(Duration::from_nanos(1)), Duration::from_millis(1).checked_sub(Duration::from_millis(2)));
    println!("{:?} {} {:?}", Duration::from_secs_f32(0.25), Duration::from_millis(1500).as_secs_f32(), Duration::new(0, 999_999_999) + Duration::from_nanos(1));
    let r = std::panic::catch_unwind(|| Duration::from_secs(1) - Duration::from_secs(2));
    println!("sub overflow panics: {}", r.is_err());
    println!("{:?}", Duration::from_secs(1).cmp(&Duration::from_millis(1000)));
}
