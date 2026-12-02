use std::cmp::Ordering;

struct DisjointSet { parent: Vec<usize>, rank: Vec<u8>, sets: usize }

impl DisjointSet {
    fn new(n: usize) -> Self { DisjointSet { parent: (0..n).collect(), rank: vec![0; n], sets: n } }
    fn find(&mut self, x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root { root = self.parent[root]; }
        let mut cur = x;
        while self.parent[cur] != root { let next = self.parent[cur]; self.parent[cur] = root; cur = next; }
        root
    }
    fn union(&mut self, a: usize, b: usize) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb { return false; }
        match self.rank[ra].cmp(&self.rank[rb]) {
            Ordering::Less => self.parent[ra] = rb,
            Ordering::Greater => self.parent[rb] = ra,
            Ordering::Equal => { self.parent[rb] = ra; self.rank[ra] += 1; }
        }
        self.sets -= 1;
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Edge { w: f32, a: usize, b: usize }

fn kruskal(n: usize, edges: &mut [Edge]) -> (f32, Vec<Edge>) {
    edges.sort_by(|x, y| x.w.partial_cmp(&y.w).unwrap().then(x.a.cmp(&y.a)).then(x.b.cmp(&y.b)));
    let mut ds = DisjointSet::new(n);
    let mut tree = Vec::new();
    let mut total = 0.0;
    for e in edges.iter() {
        if ds.union(e.a, e.b) {
            total += e.w;
            tree.push(*e);
            if tree.len() == n - 1 { break; }
        }
    }
    (total, tree)
}

fn main() {
    let pts: [(f32, f32); 7] = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (5.0, 1.0), (6.5, 3.0), (1.0, 5.5)];
    let mut edges = Vec::new();
    for i in 0..pts.len() {
        for j in i + 1..pts.len() {
            let (dx, dy) = (pts[i].0 - pts[j].0, pts[i].1 - pts[j].1);
            edges.push(Edge { w: (dx * dx + dy * dy).sqrt(), a: i, b: j });
        }
    }
    println!("{} candidate edges", edges.len());
    let (total, tree) = kruskal(pts.len(), &mut edges);
    for e in &tree { println!("  {} - {}  {:.3}", e.a, e.b, e.w); }
    println!("total weight {:.4}", total);
    println!("first edge {:?}", tree.first());
    println!("{}", total);

    let mut ds = DisjointSet::new(10);
    let pairs = [(0, 1), (2, 3), (1, 3), (4, 5), (5, 6), (6, 4), (7, 8), (0, 2)];
    let results: Vec<bool> = pairs.iter().map(|&(a, b)| ds.union(a, b)).collect();
    println!("unions: {:?}", results);
    println!("sets left: {}", ds.sets);
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut root_of = vec![usize::MAX; 10];
    for i in 0..10 {
        let r = ds.find(i);
        if root_of[r] == usize::MAX { root_of[r] = groups.len(); groups.push(vec![]); }
        groups[root_of[r]].push(i);
    }
    println!("groups: {:?}", groups);
    let sizes: Vec<usize> = { let mut s: Vec<_> = groups.iter().map(Vec::len).collect(); s.sort_unstable_by(|a, b| b.cmp(a)); s };
    println!("sizes desc: {:?}", sizes);
    let e1 = Edge { w: 1.5, a: 0, b: 1 };
    let e2 = Edge { w: f32::NAN, a: 0, b: 1 };
    println!("{:?} {:?} {}", e1.partial_cmp(&e2), e1.partial_cmp(&Edge { w: 1.5, a: 0, b: 2 }), e2 == e2);
    let n = 2000;
    let mut big = DisjointSet::new(n);
    let mut merged = 0;
    for i in 0..n { if big.union(i, (i * 37 + 11) % n) { merged += 1; } }
    println!("big: merged {} sets {}", merged, big.sets);
}
