use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

#[derive(Debug, Default)]
struct Graph {
    edges: BTreeMap<String, Vec<String>>,
}

impl Graph {
    fn from_spec(spec: &str) -> Graph {
        let mut g = Graph::default();
        for line in spec.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//")) {
            let (from, tos) = line.split_once("->").expect("edge line needs ->");
            let from = from.trim().to_string();
            let entry = g.edges.entry(from).or_default();
            for to in tos.split(',').map(|t| t.trim()).filter(|t| !t.is_empty()) {
                entry.push(to.to_string());
            }
        }
        let targets: Vec<String> = g.edges.values().flatten().cloned().collect();
        for t in targets {
            g.edges.entry(t).or_default();
        }
        g
    }

    fn bfs<'a>(&'a self, start: &'a str) -> Vec<(&'a str, usize)> {
        let mut seen = HashSet::new();
        let mut q = VecDeque::from([(start, 0usize)]);
        let mut out = vec![];
        seen.insert(start);
        while let Some((node, depth)) = q.pop_front() {
            out.push((node, depth));
            for next in &self.edges[node] {
                if seen.insert(next.as_str()) {
                    q.push_back((next, depth + 1));
                }
            }
        }
        out
    }

    fn dfs_order<'a>(&'a self, node: &'a str, seen: &mut HashSet<&'a str>, out: &mut Vec<&'a str>) {
        if !seen.insert(node) {
            return;
        }
        for next in &self.edges[node] {
            self.dfs_order(next, seen, out);
        }
        out.push(node);
    }

    fn topo_sort(&self) -> Result<Vec<&str>, Vec<&str>> {
        let mut indegree: HashMap<&str, usize> = self.edges.keys().map(|k| (k.as_str(), 0)).collect();
        for tos in self.edges.values() {
            for t in tos {
                *indegree.get_mut(t.as_str()).unwrap() += 1;
            }
        }
        let mut ready: Vec<&str> = indegree.iter().filter(|(_, &d)| d == 0).map(|(&k, _)| k).collect();
        ready.sort_unstable_by(|a, b| b.cmp(a));
        let mut order = vec![];
        while let Some(n) = ready.pop() {
            order.push(n);
            for t in &self.edges[n] {
                let d = indegree.get_mut(t.as_str()).unwrap();
                *d -= 1;
                if *d == 0 {
                    ready.push(t);
                    ready.sort_unstable_by(|a, b| b.cmp(a));
                }
            }
        }
        if order.len() == self.edges.len() {
            Ok(order)
        } else {
            let mut stuck: Vec<&str> = indegree.into_iter().filter(|&(_, d)| d > 0).map(|(k, _)| k).collect();
            stuck.sort();
            Err(stuck)
        }
    }

    fn shortest_path<'a>(&'a self, from: &'a str, to: &'a str) -> Option<Vec<&'a str>> {
        let mut prev: HashMap<&str, &str> = HashMap::new();
        let mut q = VecDeque::new();
        q.push_back(from);
        let mut seen: HashSet<&str> = [from].into_iter().collect();
        while let Some(n) = q.pop_front() {
            if n == to {
                let mut path = vec![to];
                let mut cur = to;
                while let Some(&p) = prev.get(cur) {
                    path.push(p);
                    cur = p;
                }
                path.reverse();
                return Some(path);
            }
            for next in self.edges.get(n)? {
                if seen.insert(next) {
                    prev.insert(next, n);
                    q.push_back(next);
                }
            }
        }
        None
    }
}

fn main() {
    let spec = "
        // build graph
        std -> core, alloc
        alloc -> core
        app -> std, serde, log
        serde -> std
        log -> std
        tests -> app
    ";
    let g = Graph::from_spec(spec);
    println!("{} nodes, {} edges", g.edges.len(), g.edges.values().map(Vec::len).sum::<usize>());
    for (node, depth) in g.bfs("tests") {
        println!("{}{}", "  ".repeat(depth), node);
    }
    let mut seen = HashSet::new();
    let mut post = vec![];
    g.dfs_order("tests", &mut seen, &mut post);
    println!("post-order: {}", post.join(" "));
    println!("topo: {:?}", g.topo_sort());
    println!("path: {:?}", g.shortest_path("tests", "core"));
    println!("path: {:?}", g.shortest_path("core", "tests"));
    let cyclic = Graph::from_spec("a -> b\nb -> c\nc -> a\nd -> a\ne -> d");
    println!("cyclic topo: {:?}", cyclic.topo_sort());
    let degrees: BTreeMap<usize, Vec<&String>> = g.edges.iter().fold(BTreeMap::new(), |mut acc, (k, v)| {
        acc.entry(v.len()).or_insert_with(Vec::new).push(k);
        acc
    });
    println!("{degrees:?}");
    let leaves: HashSet<&str> = g.edges.iter().filter(|(_, v)| v.is_empty()).map(|(k, _)| k.as_str()).collect();
    let mut leaves: Vec<_> = leaves.into_iter().collect();
    leaves.sort();
    println!("leaves {:?}", leaves);
}
