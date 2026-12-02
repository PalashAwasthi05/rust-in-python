use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Color { White, Gray, Black }

fn find_cycle(adj: &HashMap<u32, Vec<u32>>, nodes: &[u32]) -> Option<Vec<u32>> {
    fn dfs(u: u32, adj: &HashMap<u32, Vec<u32>>, color: &mut HashMap<u32, Color>, stack: &mut Vec<u32>) -> Option<Vec<u32>> {
        color.insert(u, Color::Gray);
        stack.push(u);
        for &v in adj.get(&u).map(Vec::as_slice).unwrap_or(&[]) {
            match color.get(&v).copied().unwrap_or(Color::White) {
                Color::Gray => {
                    let start = stack.iter().rposition(|&x| x == v).unwrap();
                    let mut cyc = stack[start..].to_vec();
                    cyc.push(v);
                    return Some(cyc);
                }
                Color::White => { if let Some(c) = dfs(v, adj, color, stack) { return Some(c); } }
                Color::Black => {}
            }
        }
        stack.pop();
        color.insert(u, Color::Black);
        None
    }
    let mut color = HashMap::new();
    for &n in nodes {
        if color.get(&n).copied().unwrap_or(Color::White) == Color::White {
            let mut stack = Vec::new();
            if let Some(c) = dfs(n, adj, &mut color, &mut stack) { return Some(c); }
        }
    }
    None
}

fn tarjan(n: usize, adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    struct St<'a> { adj: &'a [Vec<usize>], index: Vec<Option<usize>>, low: Vec<usize>, on: Vec<bool>, stack: Vec<usize>, next: usize, out: Vec<Vec<usize>> }
    fn go(s: &mut St, v: usize) {
        s.index[v] = Some(s.next);
        s.low[v] = s.next;
        s.next += 1;
        s.stack.push(v);
        s.on[v] = true;
        for i in 0..s.adj[v].len() {
            let w = s.adj[v][i];
            match s.index[w] {
                None => { go(s, w); s.low[v] = s.low[v].min(s.low[w]); }
                Some(iw) if s.on[w] => s.low[v] = s.low[v].min(iw),
                _ => {}
            }
        }
        if Some(s.low[v]) == s.index[v] {
            let mut comp = vec![];
            loop {
                let w = s.stack.pop().unwrap();
                s.on[w] = false;
                comp.push(w);
                if w == v { break; }
            }
            comp.sort();
            s.out.push(comp);
        }
    }
    let mut s = St { adj, index: vec![None; n], low: vec![0; n], on: vec![false; n], stack: vec![], next: 0, out: vec![] };
    for v in 0..n { if s.index[v].is_none() { go(&mut s, v); } }
    s.out
}

fn main() {
    let edges = [(1, 2), (2, 3), (3, 4), (4, 2), (5, 6), (1, 5)];
    let mut adj: HashMap<u32, Vec<u32>> = HashMap::new();
    for &(a, b) in &edges { adj.entry(a).or_default().push(b); }
    let nodes: Vec<u32> = (1..=6).collect();
    match find_cycle(&adj, &nodes) {
        Some(c) => println!("cycle: {}", c.iter().map(u32::to_string).collect::<Vec<_>>().join(" -> ")),
        None => println!("acyclic"),
    }
    adj.get_mut(&4).unwrap().retain(|&x| x != 2);
    println!("after removing 4->2: {:?}", find_cycle(&adj, &nodes));
    adj.entry(6).or_default().push(1);
    println!("after adding 6->1: {:?}", find_cycle(&adj, &nodes));

    let g: Vec<Vec<usize>> = vec![vec![1], vec![2, 4], vec![3, 6], vec![2, 7], vec![0, 5], vec![6], vec![5], vec![3, 6]];
    let mut sccs = tarjan(g.len(), &g);
    sccs.sort_by_key(|c| (std::cmp::Reverse(c.len()), c[0]));
    println!("sccs: {:?}", sccs);
    let undirected = [(0usize, 1usize), (1, 2), (3, 4)];
    let mut parent: Vec<usize> = (0..5).collect();
    fn root(p: &mut Vec<usize>, x: usize) -> usize { if p[x] == x { x } else { let r = root(p, p[x]); p[x] = r; r } }
    let mut has_cycle = false;
    for &(a, b) in undirected.iter().chain(&[(2, 0)]) {
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        if ra == rb { has_cycle = true; println!("undirected cycle closing at {}-{}", a, b); } else { parent[ra] = rb; }
    }
    println!("has_cycle={has_cycle} colors={:?}", [Color::White, Color::Gray, Color::Black]);
}
