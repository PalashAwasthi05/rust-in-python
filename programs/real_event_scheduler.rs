use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, BTreeSet, HashMap};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Event {
    time: u32,
    priority: u8,
    name: String,
}

impl Ord for Event {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .time
            .cmp(&self.time)
            .then_with(|| self.priority.cmp(&other.priority))
            .then_with(|| other.name.cmp(&self.name))
    }
}

impl PartialOrd for Event {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn dijkstra(adj: &HashMap<u32, Vec<(u32, u32)>>, start: u32, n: u32) -> Vec<Option<u32>> {
    let mut dist: Vec<Option<u32>> = vec![None; n as usize];
    let mut heap = BinaryHeap::new();
    dist[start as usize] = Some(0);
    heap.push(Reverse((0u32, start)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if let Some(best) = dist[u as usize] {
            if d > best {
                continue;
            }
        }
        for &(v, w) in adj.get(&u).map(|v| v.as_slice()).unwrap_or(&[]) {
            let nd = d + w;
            if dist[v as usize].map_or(true, |cur| nd < cur) {
                dist[v as usize] = Some(nd);
                heap.push(Reverse((nd, v)));
            }
        }
    }
    dist
}

fn main() {
    let mut queue = BinaryHeap::new();
    let specs = [(5, 1, "backup"), (1, 2, "boot"), (5, 9, "alert"), (3, 1, "sync"), (1, 2, "auth"), (8, 0, "shutdown"), (3, 5, "email")];
    for (time, priority, name) in specs {
        queue.push(Event { time, priority, name: name.to_string() });
    }
    println!("peek: {:?}", queue.peek().map(|e| &e.name));
    println!("len {}", queue.len());
    let mut clock = 0;
    while let Some(ev) = queue.pop() {
        if ev.time > clock {
            clock = ev.time;
            println!("-- t={clock}");
        }
        println!("   [{}] {}", ev.priority, ev.name);
        if ev.name == "sync" {
            queue.push(Event { time: ev.time + 4, priority: 3, name: "resync".into() });
        }
    }
    let mut heap: BinaryHeap<i32> = vec![3, 1, 4, 1, 5, 9, 2, 6].into();
    heap.push(7);
    println!("{:?}", heap.clone().into_sorted_vec());
    let top3: Vec<i32> = std::iter::from_fn(|| heap.pop()).take(3).collect();
    println!("{top3:?} remaining {}", heap.len());
    let mut mins: BinaryHeap<Reverse<&str>> = ["pear", "fig", "apple", "kiwi"].into_iter().map(Reverse).collect();
    print!("min-heap:");
    while let Some(Reverse(s)) = mins.pop() {
        print!(" {s}");
    }
    println!();
    let mut adj: HashMap<u32, Vec<(u32, u32)>> = HashMap::new();
    for &(a, b, w) in &[(0, 1, 4), (0, 2, 1), (2, 1, 2), (1, 3, 1), (2, 3, 5), (3, 4, 3)] {
        adj.entry(a).or_default().push((b, w));
        adj.entry(b).or_default().push((a, w));
    }
    let dist = dijkstra(&adj, 0, 6);
    for (i, d) in dist.iter().enumerate() {
        match d {
            Some(d) => println!("node {i}: {d}"),
            None => println!("node {i}: unreachable"),
        }
    }
    let set: BTreeSet<u32> = dist.iter().flatten().copied().collect();
    println!("{:?} first={:?} last={:?} range={:?}", set, set.first(), set.last(), set.range(2..5).collect::<Vec<_>>());
    let mut a = vec![Reverse(3), Reverse(1), Reverse(2)];
    a.sort();
    println!("{:?} {}", a, Reverse(1) > Reverse(2));
    println!("{:?}", 1.0f64.partial_cmp(&f64::NAN));
    println!("{:?} {:?}", "a".cmp("b"), [1, 2][..].cmp(&[1][..]));
    println!("{:?}", (1, "z").max((1, "a")));
    println!("{}", 5.clamp(1, 3));
}
