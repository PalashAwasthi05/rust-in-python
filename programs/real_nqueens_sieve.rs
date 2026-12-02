fn queens(n: usize, row: usize, cols: u32, d1: u32, d2: u32) -> u64 {
    if row == n { return 1; }
    let mut count = 0;
    let mut avail = !(cols | d1 | d2) & ((1 << n) - 1);
    while avail != 0 {
        let bit = avail & avail.wrapping_neg();
        avail ^= bit;
        count += queens(n, row + 1, cols | bit, (d1 | bit) << 1, (d2 | bit) >> 1);
    }
    count
}

fn first_solution(n: usize) -> Option<Vec<usize>> {
    fn place(n: usize, q: &mut Vec<usize>) -> bool {
        if q.len() == n { return true; }
        for c in 0..n {
            let r = q.len();
            if q.iter().enumerate().all(|(pr, &pc)| pc != c && pr.abs_diff(r) != pc.abs_diff(c)) {
                q.push(c);
                if place(n, q) { return true; }
                q.pop();
            }
        }
        false
    }
    let mut q = Vec::with_capacity(n);
    place(n, &mut q).then_some(q)
}

fn sieve(limit: usize) -> Vec<usize> {
    let mut is = vec![true; limit + 1];
    is[0] = false;
    if limit >= 1 { is[1] = false; }
    let mut i = 2;
    while i * i <= limit {
        if is[i] { for j in (i * i..=limit).step_by(i) { is[j] = false; } }
        i += 1;
    }
    is.iter().enumerate().filter_map(|(i, &p)| p.then_some(i)).collect()
}

fn segmented(lo: u64, hi: u64) -> Vec<u64> {
    let base = sieve((hi as f64).sqrt() as usize + 1);
    let mut mark = vec![true; (hi - lo) as usize];
    for &p in &base {
        let p = p as u64;
        let start = std::cmp::max(p * p, lo.div_ceil(p) * p);
        let mut m = start;
        while m < hi { mark[(m - lo) as usize] = false; m += p; }
    }
    mark.iter().zip(lo..).filter(|(keep, n)| **keep && *n > 1).map(|(_, n)| n).collect()
}

fn main() {
    for n in 1..=8 {
        print!("{}{}", queens(n, 0, 0, 0, 0), if n < 8 { "," } else { "\n" });
    }
    if let Some(sol) = first_solution(8) {
        for &c in &sol {
            println!("{}", (0..8).map(|i| if i == c { "Q " } else { ". " }).collect::<String>().trim_end());
        }
    }
    println!("{:?}", first_solution(3));
    let ps = sieve(100);
    println!("{} primes <= 100, last {:?}", ps.len(), ps.last());
    let big = sieve(5000);
    println!("pi(5000) = {}", big.len());
    let twins = big.windows(2).filter(|w| w[1] - w[0] == 2).count();
    let max_gap = big.windows(2).map(|w| (w[1] - w[0], w[0])).max().unwrap();
    println!("twins {} max gap {:?}", twins, max_gap);
    let seg = segmented(1_000_000, 1_000_200);
    println!("segment primes: {:?}", seg);
    let small_seg = segmented(0, 50);
    assert_eq!(small_seg, sieve(49).into_iter().map(|p| p as u64).collect::<Vec<_>>());
    println!("goldbach 100: {:?}", ps.iter().filter(|&&p| p <= 50 && ps.binary_search(&(100 - p)).is_ok()).map(|&p| (p, 100 - p)).collect::<Vec<_>>());
    println!("{:?} {:?} {}", 7u64.div_ceil(2), 10usize.checked_next_power_of_two(), u32::MAX.count_ones());
}
