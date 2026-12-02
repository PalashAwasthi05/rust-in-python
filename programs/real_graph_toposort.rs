use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fmt;

#[derive(Debug)]
struct Cycle(Vec<String>);

impl fmt::Display for Cycle {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "dependency cycle among: {}", self.0.join(", "))
    }
}

fn kahn(deps: &BTreeMap<&str, Vec<&str>>) -> Result<Vec<String>, Cycle> {
    let mut indeg: BTreeMap<&str, usize> = BTreeMap::new();
    let mut users: HashMap<&str, Vec<&str>> = HashMap::new();
    for (&node, reqs) in deps {
        indeg.entry(node).or_insert(0);
        for &r in reqs {
            indeg.entry(r).or_insert(0);
            *indeg.get_mut(node).unwrap() += 1;
            users.entry(r).or_default().push(node);
        }
    }
    let mut ready: BTreeSet<&str> = indeg.iter().filter(|(_, &d)| d == 0).map(|(&n, _)| n).collect();
    let mut order = Vec::with_capacity(indeg.len());
    while let Some(n) = ready.pop_first() {
        order.push(n.to_string());
        if let Some(us) = users.get(n) {
            for &u in us {
                let d = indeg.get_mut(u).unwrap();
                *d -= 1;
                if *d == 0 { ready.insert(u); }
            }
        }
    }
    if order.len() == indeg.len() {
        Ok(order)
    } else {
        Err(Cycle(indeg.into_iter().filter(|&(_, d)| d > 0).map(|(n, _)| n.to_owned()).collect()))
    }
}

fn levels(order: &[String], deps: &BTreeMap<&str, Vec<&str>>) -> BTreeMap<usize, Vec<String>> {
    let mut level: HashMap<&str, usize> = HashMap::new();
    for n in order {
        let l = deps.get(n.as_str()).map_or(0, |rs| rs.iter().map(|r| level[r] + 1).max().unwrap_or(0));
        level.insert(n.as_str(), l);
    }
    let mut out: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (n, l) in level { out.entry(l).or_default().push(n.to_string()); }
    for v in out.values_mut() { v.sort(); }
    out
}

fn parse(spec: &str) -> BTreeMap<&str, Vec<&str>> {
    spec.lines()
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim(), v.split(',').map(str::trim).filter(|s| !s.is_empty()).collect()))
        .collect()
}

fn main() {
    let spec = "app: net, ui, log
net: log, tls
tls: crypto
ui: gfx, log
gfx: math
crypto: math
log:
bench: app, math";
    let deps = parse(spec);
    println!("{:?}", deps);
    match kahn(&deps) {
        Ok(order) => {
            println!("build order: {}", order.join(" "));
            for (l, ns) in levels(&order, &deps) { println!("  level {l}: {ns:?}"); }
        }
        Err(c) => println!("error: {c}"),
    }
    let cyclic = parse("a: b\nb: c\nc: a\nd: a\ne:");
    match kahn(&cyclic) {
        Ok(o) => println!("unexpected {:?}", o),
        Err(c) => { println!("error: {}", c); println!("{:?}", c); }
    }
    let courses: Vec<(u32, u32)> = vec![(1, 0), (2, 0), (3, 1), (3, 2), (4, 3)];
    let n = 5;
    let mut indeg = vec![0; n];
    let mut adj = vec![Vec::new(); n];
    for &(c, pre) in &courses { adj[pre as usize].push(c as usize); indeg[c as usize] += 1; }
    let mut q: VecDeque<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut taken = vec![];
    while let Some(u) = q.pop_front() {
        taken.push(u);
        for &v in &adj[u] { indeg[v] -= 1; if indeg[v] == 0 { q.push_back(v); } }
    }
    println!("courses: {:?} can finish: {}", taken, taken.len() == n);
}
