use std::collections::{BTreeMap, HashMap, HashSet};

const LOG: &str = "2024-03-01T10:00:01 INFO  api   GET /users 200 12ms
2024-03-01T10:00:02 INFO  api   GET /users/7 200 8ms
2024-03-01T10:00:02 WARN  db    slow query users 450ms
2024-03-01T10:00:03 ERROR api   POST /orders 500 1203ms
2024-03-01T10:00:05 INFO  api   GET /health 200 1ms
2024-03-01T10:00:05 INFO  auth  login alice 200 33ms
2024-03-01T10:00:06 ERROR auth  login mallory 401 5ms
2024-03-01T10:00:06 ERROR auth  login mallory 401 4ms
2024-03-01T10:00:07 INFO  api   GET /orders 200 98ms
2024-03-01T10:00:09 WARN  api   GET /orders 429 2ms
2024-03-01T10:00:10 INFO  db    vacuum done 3001ms
malformed line here
2024-03-01T10:00:11 INFO  api   DELETE /users/7 204 17ms";

#[derive(Debug)]
struct Rec<'a> { sec: u32, level: &'a str, svc: &'a str, msg: Vec<&'a str>, ms: Option<u32> }

fn parse(line: &str) -> Option<Rec<'_>> {
    let mut parts = line.split_whitespace();
    let ts = parts.next()?;
    let (_, time) = ts.split_once('T')?;
    let sec = time.split(':').map(|p| p.parse::<u32>().ok()).collect::<Option<Vec<_>>>()?.iter().fold(0, |a, x| a * 60 + x);
    let level = parts.next()?;
    let svc = parts.next()?;
    let msg: Vec<&str> = parts.collect();
    let ms = msg.last().and_then(|m| m.strip_suffix("ms")).and_then(|n| n.parse().ok());
    Some(Rec { sec, level, svc, msg, ms })
}

fn percentile(sorted: &[u32], p: f64) -> u32 {
    let rank = (p / 100.0 * (sorted.len() - 1) as f64).round() as usize;
    sorted[rank]
}

fn main() {
    let (recs, bad): (Vec<_>, Vec<_>) = LOG.lines().map(|l| (l, parse(l))).partition(|(_, r)| r.is_some());
    let recs: Vec<Rec> = recs.into_iter().map(|(_, r)| r.unwrap()).collect();
    println!("parsed {} bad {:?}", recs.len(), bad.iter().map(|(l, _)| *l).collect::<Vec<_>>());

    let levels = recs.iter().fold(BTreeMap::new(), |mut m, r| { *m.entry(r.level).or_insert(0usize) += 1; m });
    println!("levels {:?}", levels);
    let mut by_svc: HashMap<&str, Vec<u32>> = HashMap::new();
    for r in &recs { if let Some(ms) = r.ms { by_svc.entry(r.svc).or_default().push(ms); } }
    let mut svcs: Vec<(&str, Vec<u32>)> = by_svc.into_iter().collect();
    svcs.sort_by_key(|(s, _)| *s);
    for (svc, mut lat) in svcs {
        lat.sort_unstable();
        let mean = lat.iter().map(|&x| x as f64).sum::<f64>() / lat.len() as f64;
        println!("{:<5} n={:<2} min={:<4} p50={:<4} p90={:<5} max={:<5} mean={:>8.2}", svc, lat.len(), lat[0],
                 percentile(&lat, 50.0), percentile(&lat, 90.0), lat.last().unwrap(), mean);
    }
    let gaps: Vec<u32> = recs.windows(2).map(|w| w[1].sec - w[0].sec).collect();
    let max_gap = gaps.iter().enumerate().max_by_key(|&(_, g)| g).unwrap();
    println!("gaps {:?} biggest after line {}", gaps, max_gap.0 + 1);
    let bursts: Vec<usize> = recs.chunk_by(|a, b| a.sec == b.sec).map(|c| c.len()).filter(|&n| n > 1).collect();
    println!("bursts {:?}", bursts);
    let errors: Vec<String> = recs.iter().filter(|r| r.level == "ERROR").map(|r| format!("{}@{}", r.svc, r.sec % 60)).collect();
    println!("errors {}", errors.join(", "));
    let mut seen = HashSet::new();
    let unique_paths: Vec<&str> = recs.iter().filter(|r| r.svc == "api").filter_map(|r| r.msg.get(1).copied())
        .map(|p| p.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('/'))
        .filter(|p| seen.insert(*p)).collect();
    println!("paths {:?}", unique_paths);
    let codes: BTreeMap<u16, usize> = recs.iter().filter_map(|r| r.msg.iter().rev().nth(1)?.parse::<u16>().ok())
        .fold(BTreeMap::new(), |mut m, c| { *m.entry(c).or_default() += 1; m });
    println!("codes {:?}", codes);
    let (ok, fail): (Vec<u16>, Vec<u16>) = codes.keys().partition(|&&c| c < 400);
    println!("ok {:?} fail {:?}", ok, fail);
    let failed_logins: HashMap<&str, usize> = recs.iter().filter(|r| r.svc == "auth" && r.level == "ERROR")
        .map(|r| r.msg[1]).fold(HashMap::new(), |mut m, u| { *m.entry(u).or_default() += 1; m });
    println!("failed logins {:?}", failed_logins);
    let slow: Vec<_> = recs.iter().filter(|r| r.ms.map_or(false, |ms| ms > 400)).map(|r| (r.svc, r.ms.unwrap())).collect();
    println!("slow {:?}", slow);
    let words: String = recs.iter().flat_map(|r| r.msg.first()).map(|w| w.chars().next().unwrap()).collect();
    println!("first letters {}", words);
    let acc = recs.iter().scan((0u32, 0u32), |st, r| { st.0 += 1; if r.level != "INFO" { st.1 += 1; } Some(st.1 * 100 / st.0) }).collect::<Vec<_>>();
    println!("non-info % over time {:?}", acc);
    let lvl_rank = |l: &str| match l { "ERROR" => 3, "WARN" => 2, _ => 1 };
    let worst = recs.iter().rev().max_by_key(|r| (lvl_rank(r.level), r.ms.unwrap_or(0))).map(|r| r.msg.join(" "));
    println!("worst {:?}", worst);
    let total_ms: u32 = recs.iter().filter_map(|r| r.ms).sum();
    let longest_msg = recs.iter().map(|r| r.msg.join(" ")).max_by(|a, b| a.len().cmp(&b.len()).then(b.cmp(a))).unwrap_or_default();
    println!("total {}ms longest {:?}", total_ms, longest_msg);
    let line_lens: Vec<usize> = LOG.split_terminator('\n').map(str::len).collect();
    println!("{:?}", line_lens.iter().rev().take(3).collect::<Vec<_>>());
    let last_field: Vec<&str> = LOG.lines().take(3).filter_map(|l| l.rsplit(' ').next()).collect();
    println!("{:?} {:?}", last_field, LOG.char_indices().filter(|(_, c)| *c == 'T').map(|(i, _)| i).take(3).collect::<Vec<_>>());
}
