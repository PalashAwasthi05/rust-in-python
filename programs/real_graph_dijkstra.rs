use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

struct Graph { names: Vec<&'static str>, adj: Vec<Vec<(usize, u64)>> }

impl Graph {
    fn new() -> Self { Graph { names: Vec::new(), adj: Vec::new() } }
    fn node(&mut self, name: &'static str) -> usize {
        if let Some(i) = self.names.iter().position(|&n| n == name) { return i; }
        self.names.push(name);
        self.adj.push(Vec::new());
        self.names.len() - 1
    }
    fn edge(&mut self, a: &'static str, b: &'static str, w: u64) {
        let (a, b) = (self.node(a), self.node(b));
        self.adj[a].push((b, w));
        self.adj[b].push((a, w));
    }
    fn dijkstra(&self, src: usize) -> (Vec<Option<u64>>, Vec<Option<usize>>) {
        let n = self.adj.len();
        let mut dist: Vec<Option<u64>> = vec![None; n];
        let mut prev = vec![None; n];
        let mut heap = BinaryHeap::new();
        dist[src] = Some(0);
        heap.push(Reverse((0u64, src)));
        let mut pops = 0;
        while let Some(Reverse((d, u))) = heap.pop() {
            pops += 1;
            if dist[u].is_some_and(|best| d > best) { continue; }
            for &(v, w) in &self.adj[u] {
                let nd = d + w;
                if dist[v].map_or(true, |cur| nd < cur) {
                    dist[v] = Some(nd);
                    prev[v] = Some(u);
                    heap.push(Reverse((nd, v)));
                }
            }
        }
        println!("heap pops: {}", pops);
        (dist, prev)
    }
}

fn main() {
    let mut g = Graph::new();
    for (a, b, w) in [("A", "B", 7), ("A", "C", 9), ("A", "F", 14), ("B", "C", 10), ("B", "D", 15),
                      ("C", "D", 11), ("C", "F", 2), ("D", "E", 6), ("E", "F", 9), ("G", "H", 1)] {
        g.edge(a, b, w);
    }
    let (dist, prev) = g.dijkstra(0);
    let mut table = BTreeMap::new();
    for (i, d) in dist.iter().enumerate() { table.insert(g.names[i], *d); }
    for (name, d) in &table {
        match d {
            Some(d) => println!("{name}: {d:>3}"),
            None => println!("{name}: unreachable"),
        }
    }
    let target = g.names.iter().position(|&n| n == "E").unwrap();
    let path: Vec<&str> = std::iter::successors(Some(target), |&v| prev[v]).map(|v| g.names[v]).collect::<Vec<_>>().into_iter().rev().collect();
    println!("path to E: {}", path.join(" -> "));

    let mut heap: BinaryHeap<Reverse<(u64, usize)>> = vec![Reverse((5, 1)), Reverse((1, 9)), Reverse((5, 0)), Reverse((3, 3))].into();
    println!("peek: {:?}", heap.peek());
    heap.push(Reverse((0, 100)));
    println!("len {} sorted {:?}", heap.len(), heap.clone().into_sorted_vec());
    let mut drained = Vec::new();
    while let Some(Reverse(x)) = heap.pop() { drained.push(x); }
    println!("drained: {:?}", drained);

    let size = 40usize;
    let cost = |r: usize, c: usize| -> u64 { ((r * 7 + c * 13) % 9 + 1) as u64 };
    let mut best = vec![vec![u64::MAX; size]; size];
    let mut pq = BinaryHeap::new();
    best[0][0] = 0;
    pq.push(Reverse((0u64, 0usize, 0usize)));
    while let Some(Reverse((d, r, c))) = pq.pop() {
        if d > best[r][c] { continue; }
        if (r, c) == (size - 1, size - 1) { break; }
        let cand = [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)];
        for (nr, nc) in cand {
            if nr >= size || nc >= size { continue; }
            let nd = d + cost(nr, nc);
            if nd < best[nr][nc] { best[nr][nc] = nd; pq.push(Reverse((nd, nr, nc))); }
        }
    }
    println!("grid min cost: {}", best[size - 1][size - 1]);
}
