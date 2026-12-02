const INF: i64 = i64::MAX / 4;

fn floyd(w: &mut Vec<Vec<i64>>, next: &mut Vec<Vec<Option<usize>>>) -> bool {
    let n = w.len();
    for k in 0..n {
        for i in 0..n {
            if w[i][k] == INF { continue; }
            for j in 0..n {
                let through = w[i][k].saturating_add(w[k][j]);
                if w[k][j] != INF && through < w[i][j] {
                    w[i][j] = through;
                    next[i][j] = next[i][k];
                }
            }
        }
    }
    (0..n).all(|i| w[i][i] >= 0)
}

fn path(next: &[Vec<Option<usize>>], mut u: usize, v: usize) -> Vec<usize> {
    if next[u][v].is_none() { return vec![]; }
    let mut p = vec![u];
    while u != v { u = next[u][v].unwrap(); p.push(u); }
    p
}

fn show(w: &[Vec<i64>]) {
    print!("{:>5}", "");
    for j in 0..w.len() { print!("{:>5}", j); }
    println!();
    for (i, row) in w.iter().enumerate() {
        print!("{:>5}", i);
        for &x in row {
            if x >= INF / 2 { print!("{:>5}", "∞"); } else { print!("{:>5}", x); }
        }
        println!();
    }
}

fn main() {
    let n = 6;
    let edges: &[(usize, usize, i64)] = &[(0, 1, 3), (0, 2, 8), (1, 3, 1), (1, 4, -4), (2, 1, 4), (3, 0, 2), (3, 2, -5), (4, 3, 6)];
    let mut w = vec![vec![INF; n]; n];
    let mut next = vec![vec![None; n]; n];
    for i in 0..n { w[i][i] = 0; next[i][i] = Some(i); }
    for &(a, b, c) in edges { w[a][b] = c; next[a][b] = Some(b); }
    let ok = floyd(&mut w, &mut next);
    println!("no negative cycle: {}", ok);
    show(&w);
    for (a, b) in [(0, 2), (2, 4), (4, 2), (5, 0), (3, 3)] {
        let p = path(&next, a, b);
        if p.is_empty() { println!("{a}->{b}: none"); } else { println!("{a}->{b}: {:?} cost {}", p, w[a][b]); }
    }
    let mut w2 = vec![vec![INF; 3]; 3];
    let mut n2 = vec![vec![None; 3]; 3];
    for i in 0..3 { w2[i][i] = 0; }
    for &(a, b, c) in &[(0usize, 1usize, 1i64), (1, 2, -1), (2, 0, -1)] { w2[a][b] = c; n2[a][b] = Some(b); }
    println!("negative cycle detected: {}", !floyd(&mut w2, &mut n2));
    let diag: Vec<i64> = (0..3).map(|i| w2[i][i]).collect();
    println!("diag {:?}", diag);
    let size = 30;
    let mut g = vec![vec![INF; size]; size];
    let mut nx = vec![vec![None; size]; size];
    for i in 0..size {
        g[i][i] = 0;
        let j = (i + 1) % size;
        g[i][j] = (i as i64 % 5) + 1;
        nx[i][j] = Some(j);
        let k = (i * 7 + 3) % size;
        if k != i && g[i][k] == INF { g[i][k] = 9; nx[i][k] = Some(k); }
    }
    floyd(&mut g, &mut nx);
    let total: i64 = g.iter().flatten().sum();
    let ecc = (0..size).map(|i| *g[i].iter().max().unwrap()).min().unwrap();
    println!("ring: sum {} radius {} longest {:?}", total, ecc, path(&nx, 0, size - 1).len());
    println!("{:>6}|{:<6}|{:^6}|", "∞", "αβ", "日本");
}
