use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone)]
struct Sale {
    region: &'static str,
    product: &'static str,
    units: u32,
    price: f64,
}

const DATA: &str = "north,apple,10,0.5
south,pear,4,0.75
north,pear,7,0.8
east,apple,0,0.5
south,apple,12,0.45
east,plum,3,1.25
north,plum,9,1.1
west,apple,6,0.55
south,plum,2,1.3
west,pear,11,0.7";

fn parse_line(line: &'static str) -> Result<Sale, String> {
    let f: Vec<&'static str> = line.split(',').collect();
    if f.len() != 4 {
        return Err(format!("bad line {line:?}"));
    }
    Ok(Sale {
        region: f[0],
        product: f[1],
        units: f[2].parse().map_err(|e| format!("{e}"))?,
        price: f[3].parse().map_err(|e: std::num::ParseFloatError| e.to_string())?,
    })
}

fn main() {
    let sales: Result<Vec<Sale>, String> = DATA.lines().map(parse_line).collect();
    let sales = sales.unwrap();
    let bad: Result<Vec<Sale>, String> = "a,b,c,d\nx,y".lines().map(parse_line).collect();
    println!("bad: {:?}", bad.map(|v| v.len()));
    let bad2: Result<Vec<u32>, _> = ["1", "2", "x3"].iter().map(|s| s.parse::<u32>()).collect();
    println!("bad2: {:?}", bad2);

    let by_region = sales.iter().fold(BTreeMap::new(), |mut m: BTreeMap<&str, Vec<&Sale>>, s| {
        m.entry(s.region).or_default().push(s);
        m
    });
    for (r, v) in &by_region {
        let revenue: f64 = v.iter().map(|s| s.units as f64 * s.price).sum();
        println!("{r:>6}: {} sales, revenue {revenue:8.3}", v.len());
    }

    let units: Vec<u32> = sales.iter().map(|s| s.units).collect();
    let moving: Vec<f64> = units.windows(3).map(|w| w.iter().sum::<u32>() as f64 / 3.0).collect();
    println!("moving avg: {:.2?}", moving);
    let chunk_sums: Vec<u32> = units.chunks(4).map(|c| c.iter().sum()).collect();
    println!("chunk sums: {:?} exact rem {:?}", chunk_sums, units.chunks_exact(4).remainder());
    let running: Vec<u32> = units.iter().scan(0, |acc, &u| { *acc += u; Some(*acc) }).collect();
    println!("running: {:?}", running);
    let until_big: Vec<_> = units.iter().take_while(|&&u| u < 12).collect();
    println!("take_while: {:?}", until_big);
    let skipped: Vec<_> = units.iter().skip_while(|u| **u != 0).skip(1).collect();
    println!("skip_while: {:?}", skipped);
    let letters: String = sales.iter().flat_map(|s| s.product.chars().take(2)).collect();
    println!("letters: {letters}");
    let rev_step: Vec<_> = (0..units.len()).rev().step_by(3).map(|i| units[i]).collect();
    println!("rev step: {:?}", rev_step);
    let pairs: Vec<(u32, &str)> = units.iter().copied().zip(sales.iter().map(|s| s.product)).filter(|(u, _)| u % 2 == 1).collect();
    println!("odd pairs: {:?}", pairs);
    let (big, small): (Vec<&Sale>, Vec<&Sale>) = sales.iter().partition(|s| s.units >= 7);
    println!("big {} small {}", big.len(), small.len());
    let (names, prices): (Vec<&str>, Vec<f64>) = sales.iter().map(|s| (s.product, s.price)).unzip();
    println!("names {:?}\nprices {:?}", names, prices);
    let cheapest = sales.iter().min_by(|a, b| a.price.partial_cmp(&b.price).unwrap()).unwrap();
    let most = sales.iter().max_by_key(|s| s.units).unwrap();
    println!("cheapest {} {} / most {} {}", cheapest.region, cheapest.product, most.region, most.units);
    let product: u64 = units.iter().filter(|&&u| u > 0).map(|&u| u as u64).product();
    println!("product of nonzero units: {product}");

    let mut it = units.iter().peekable();
    let mut runs = Vec::new();
    while let Some(&first) = it.next() {
        let mut len = 1;
        while let Some(&&next) = it.peek() {
            if (next > first) == (first > 5) { len += 1; it.next(); } else { break; }
        }
        runs.push((first, len));
    }
    println!("runs: {:?}", runs);
    let mut pk = [1, 1, 2, 3, 3, 3].iter().peekable();
    let mut grouped = vec![];
    while let Some(x) = pk.next() {
        let mut n = 1;
        while pk.next_if_eq(&x).is_some() { n += 1; }
        grouped.push(format!("{x}x{n}"));
    }
    println!("{}", grouped.join(" "));

    let totals: HashMap<&str, u32> = sales.iter().map(|s| (s.product, s.units)).fold(HashMap::new(), |mut m, (p, u)| {
        *m.entry(p).or_insert(0) += u;
        m
    });
    let mut tv: Vec<_> = totals.into_iter().collect();
    tv.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("totals: {:?}", tv);
    let lookup: HashMap<_, _> = sales.iter().enumerate().map(|(i, s)| (i, s.region)).collect();
    println!("lookup[3]={} len={}", lookup[&3], lookup.len());
    let all_pos: Option<Vec<u32>> = units.iter().map(|&u| if u > 0 { Some(u * 2) } else { None }).collect();
    let some_pos: Option<Vec<u32>> = units.iter().take(3).map(|&u| u.checked_mul(2)).collect();
    println!("{:?} {:?}", all_pos, some_pos);
    let csv: String = units.iter().map(|u| u.to_string()).collect::<Vec<_>>().join(";");
    println!("{csv}");
    let pos = sales.iter().position(|s| s.region == "west");
    let rpos = sales.iter().rposition(|s| s.region == "north");
    println!("pos {:?} rpos {:?} any {} all {}", pos, rpos, units.iter().any(|&u| u == 0), units.iter().all(|&u| u < 20));
    let last_word = sales.iter().rev().find_map(|s| (s.units > 10).then(|| s.product));
    println!("last >10: {:?}, count={}", last_word, sales.iter().filter(|s| s.product == "apple").count());
    let avg = units.iter().sum::<u32>() as f64 / units.len() as f64;
    let var = units.iter().map(|&u| (u as f64 - avg).powi(2)).sum::<f64>() / units.len() as f64;
    println!("avg {avg:.3} stddev {:.4} max {:?} min {:?}", var.sqrt(), units.iter().max(), units.iter().min());
    let chained: Vec<_> = (1..=3).chain(7..9).rev().collect();
    let flat: Vec<i32> = vec![vec![1, 2], vec![], vec![3]].into_iter().flatten().collect();
    println!("{chained:?} {flat:?} {:?}", (1..=4).map(|x| x * x).reduce(|a, b| a + b));
    let interleaved: Vec<_> = ["a", "b", "c"].iter().cycle().take(7).enumerate().map(|(i, s)| format!("{s}{i}")).collect();
    println!("{:?} last={:?} nth={:?}", interleaved, interleaved.last(), interleaved.iter().nth(4));
}
