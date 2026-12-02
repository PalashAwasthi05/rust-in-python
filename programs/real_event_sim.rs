use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind { Arrive { customer: u32 }, Depart { teller: usize }, Report }

#[derive(Debug, PartialEq, Eq)]
struct Event { time: u64, seq: u64, kind: Kind }

impl Ord for Event {
    fn cmp(&self, other: &Self) -> Ordering {
        other.time.cmp(&self.time).then_with(|| other.seq.cmp(&self.seq))
    }
}
impl PartialOrd for Event { fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) } }

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn range(&mut self, lo: u64, hi: u64) -> u64 { lo + self.next() % (hi - lo) }
}

#[derive(Default)]
struct Stats { served: u32, total_wait: u64, max_wait: u64, max_queue: usize }

impl fmt::Display for Stats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let avg = if self.served == 0 { 0.0 } else { self.total_wait as f64 / self.served as f64 };
        write!(f, "served={} avg_wait={:.2} max_wait={} max_queue={}", self.served, avg, self.max_wait, self.max_queue)
    }
}

struct Sim { now: u64, seq: u64, heap: BinaryHeap<Event>, queue: VecDeque<(u32, u64)>, tellers: Vec<Option<u32>>, rng: Rng, stats: Stats, log: Vec<String> }

impl Sim {
    fn schedule(&mut self, at: u64, kind: Kind) {
        self.seq += 1;
        self.heap.push(Event { time: at, seq: self.seq, kind });
    }
    fn start_service(&mut self, teller: usize) {
        if let Some((cust, arrived)) = self.queue.pop_front() {
            let wait = self.now - arrived;
            self.stats.total_wait += wait;
            self.stats.max_wait = self.stats.max_wait.max(wait);
            self.tellers[teller] = Some(cust);
            let dur = self.rng.range(3, 12);
            self.schedule(self.now + dur, Kind::Depart { teller });
            if self.log.len() < 12 { self.log.push(format!("t={:>3} teller {} takes #{} (waited {})", self.now, teller, cust, wait)); }
        }
    }
    fn run(&mut self, until: u64) {
        while let Some(ev) = self.heap.pop() {
            if ev.time > until { self.heap.push(ev); break; }
            self.now = ev.time;
            match ev.kind {
                Kind::Arrive { customer } => {
                    self.queue.push_back((customer, self.now));
                    self.stats.max_queue = self.stats.max_queue.max(self.queue.len());
                    let gap = self.rng.range(1, 6);
                    self.schedule(self.now + gap, Kind::Arrive { customer: customer + 1 });
                    if let Some(free) = self.tellers.iter().position(Option::is_none) { self.start_service(free); }
                }
                Kind::Depart { teller } => {
                    self.tellers[teller] = None;
                    self.stats.served += 1;
                    self.start_service(teller);
                }
                Kind::Report => {
                    let busy = self.tellers.iter().filter(|t| t.is_some()).count();
                    println!("[report t={}] busy={} queued={} {}", self.now, busy, self.queue.len(), self.stats);
                    self.schedule(self.now + 100, Kind::Report);
                }
            }
        }
    }
}

fn main() {
    for tellers in [1usize, 2, 3] {
        let mut sim = Sim { now: 0, seq: 0, heap: BinaryHeap::new(), queue: VecDeque::new(), tellers: vec![None; tellers], rng: Rng(0x2545F4914F6CDD1D), stats: Stats::default(), log: vec![] };
        sim.schedule(0, Kind::Arrive { customer: 1 });
        sim.schedule(100, Kind::Report);
        sim.run(300);
        println!("== {} teller(s): {}", tellers, sim.stats);
        if tellers == 2 { for l in &sim.log { println!("  {l}"); } }
        println!("   pending events {} next {:?}", sim.heap.len(), sim.heap.peek().map(|e| (e.time, e.kind)));
    }
    let mut h = BinaryHeap::from(vec![Event { time: 5, seq: 2, kind: Kind::Report }, Event { time: 5, seq: 1, kind: Kind::Report }, Event { time: 1, seq: 9, kind: Kind::Report }]);
    let order: Vec<(u64, u64)> = std::iter::from_fn(|| h.pop()).map(|e| (e.time, e.seq)).collect();
    println!("{:?}", order);
}
