use std::collections::{HashMap, HashSet, VecDeque};

const MAZE: &str = "\
##########
#S..#....#
#.#.#.##.#
#.#...#..#
#.####.#.#
#......#E#
##########";

type Pos = (usize, usize);

fn neighbors(grid: &[Vec<char>], (r, c): Pos) -> impl Iterator<Item = Pos> + '_ {
    const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    DIRS.iter().filter_map(move |&(dr, dc)| {
        let nr = r.checked_add_signed(dr)?;
        let nc = c.checked_add_signed(dc)?;
        let row = grid.get(nr)?;
        match row.get(nc) { Some('#') | None => None, Some(_) => Some((nr, nc)) }
    })
}

fn bfs(grid: &[Vec<char>], start: Pos, goal: Pos) -> Option<Vec<Pos>> {
    let mut prev: HashMap<Pos, Pos> = HashMap::new();
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from(vec![start]);
    while let Some(cur) = queue.pop_front() {
        if cur == goal {
            let mut path = vec![cur];
            let mut at = cur;
            while let Some(&p) = prev.get(&at) { path.push(p); at = p; }
            path.reverse();
            return Some(path);
        }
        for n in neighbors(grid, cur) {
            if seen.insert(n) { prev.insert(n, cur); queue.push_back(n); }
        }
    }
    None
}

fn word_ladder(start: &str, end: &str, dict: &[&str]) -> Option<usize> {
    let words: HashSet<&str> = dict.iter().copied().collect();
    let mut dist = HashMap::from([(start.to_string(), 1usize)]);
    let mut q = VecDeque::new();
    q.push_back(start.to_string());
    while let Some(w) = q.pop_front() {
        let d = dist[&w];
        if w == end { return Some(d); }
        let mut chars: Vec<char> = w.chars().collect();
        for i in 0..chars.len() {
            let orig = chars[i];
            for c in 'a'..='z' {
                if c == orig { continue; }
                chars[i] = c;
                let cand: String = chars.iter().collect();
                if words.contains(cand.as_str()) && !dist.contains_key(&cand) {
                    dist.insert(cand.clone(), d + 1);
                    q.push_back(cand);
                }
            }
            chars[i] = orig;
        }
    }
    None
}

fn main() {
    let mut grid: Vec<Vec<char>> = MAZE.lines().map(|l| l.chars().collect()).collect();
    let find = |ch: char| -> Pos {
        grid.iter().enumerate().find_map(|(r, row)| row.iter().position(|&c| c == ch).map(|c| (r, c))).unwrap()
    };
    let (s, e) = (find('S'), find('E'));
    println!("start {:?} end {:?}", s, e);
    let path = bfs(&grid, s, e).expect("reachable");
    println!("steps: {}", path.len() - 1);
    for &(r, c) in &path[1..path.len() - 1] { grid[r][c] = '*'; }
    for row in &grid { println!("{}", row.iter().collect::<String>()); }
    grid[1][3] = '#';
    grid[3][3] = '#';
    println!("blocked: {:?}", bfs(&grid, s, e).map(|p| p.len()));
    let dict = ["hot", "dot", "dog", "lot", "log", "cog", "hit"];
    println!("ladder hit->cog: {:?}", word_ladder("hit", "cog", &dict));
    println!("ladder hit->xyz: {:?}", word_ladder("hit", "xyz", &dict));
    let adj: Vec<Vec<usize>> = vec![vec![1, 2], vec![3], vec![3, 4], vec![5], vec![5], vec![], vec![0]];
    let mut dist = vec![usize::MAX; adj.len()];
    dist[0] = 0;
    let mut q: VecDeque<usize> = [0].into_iter().collect();
    while let Some(u) = q.pop_front() {
        for &v in &adj[u] { if dist[v] == usize::MAX { dist[v] = dist[u] + 1; q.push_back(v); } }
    }
    let shown: Vec<String> = dist.iter().map(|&d| if d == usize::MAX { "inf".into() } else { d.to_string() }).collect();
    println!("dist: [{}]", shown.join(", "));
    println!("{:?}", dist.iter().filter(|&&d| d != usize::MAX).max());
}
