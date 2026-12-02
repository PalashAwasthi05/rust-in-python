use std::collections::{BTreeMap, HashMap};
use std::io::{self, BufRead, BufReader, Cursor};

const LOG: &str = "2026-11-30T10:00:01Z INFO  api    GET /users 200 12ms
2026-11-30T10:00:02Z INFO  api    GET /users/42 200 8ms
2026-11-30T10:00:02Z WARN  db     slow query took 950ms
2026-11-30T10:00:03Z ERROR api    POST /orders 500 120ms
2026-11-30T10:00:04Z INFO  api    GET /health 200 1ms
garbage line without structure
2026-11-30T10:01:00Z INFO  api    GET /users 304 3ms
2026-11-30T10:01:05Z ERROR worker job 17 failed: timeout after 30s
2026-11-30T10:01:06Z INFO  api    DELETE /users/42 204 15ms
2026-11-30T10:02:10Z DEBUG api    cache hit ratio 0.93
2026-11-30T10:02:11Z INFO  api    GET /orders?page=2 200 44ms
2026-11-30T10:02:12Z ERROR api    GET /orders/x 400 2ms
";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Level { Debug, Info, Warn, Error }

impl std::str::FromStr for Level {
    type Err = ();
    fn from_str(s: &str) -> Result<Level, ()> {
        Ok(match s { "DEBUG" => Level::Debug, "INFO" => Level::Info, "WARN" => Level::Warn, "ERROR" => Level::Error, _ => return Err(()) })
    }
}

#[derive(Debug)]
struct Entry<'a> { minute: &'a str, level: Level, component: &'a str, message: &'a str }

fn parse_line(line: &str) -> Option<Entry<'_>> {
    let mut parts = line.splitn(4, char::is_whitespace).filter(|p| !p.is_empty());
    let ts = parts.next()?;
    if ts.len() < 16 || !ts.ends_with('Z') { return None; }
    let level = parts.next()?.parse().ok()?;
    let rest = line[ts.len()..].trim_start();
    let rest = rest[rest.find(' ')?..].trim_start();
    let (component, message) = rest.split_once(char::is_whitespace)?;
    Some(Entry { minute: &ts[11..16], level, component, message: message.trim() })
}

struct Request<'a> { method: &'a str, path: &'a str, status: u16, ms: u32 }

fn parse_request(msg: &str) -> Option<Request<'_>> {
    let mut it = msg.split(' ');
    let method = it.next()?;
    if !method.chars().all(|c| c.is_ascii_uppercase()) { return None; }
    let path = it.next()?;
    let status = it.next()?.parse().ok()?;
    let ms = it.next()?.strip_suffix("ms")?.parse().ok()?;
    Some(Request { method, path: path.split('?').next().unwrap(), status, ms })
}

fn percentile(sorted: &[u32], p: f64) -> u32 {
    let idx = ((p / 100.0) * (sorted.len() - 1) as f64).round() as usize;
    sorted[idx]
}

fn main() -> io::Result<()> {
    let reader = BufReader::new(Cursor::new(LOG));
    let lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;
    let mut bad = 0;
    let entries: Vec<Entry> = lines.iter().filter_map(|l| { let e = parse_line(l); if e.is_none() { bad += 1; } e }).collect();
    println!("{} entries, {} unparseable", entries.len(), bad);
    let mut by_level: BTreeMap<Level, usize> = BTreeMap::new();
    for e in &entries { *by_level.entry(e.level).or_insert(0) += 1; }
    println!("{:?}", by_level);
    let mut per_minute: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for e in &entries {
        let slot = per_minute.entry(e.minute).or_default();
        slot.0 += 1;
        if e.level >= Level::Warn { slot.1 += 1; }
    }
    for (m, (n, w)) in &per_minute { println!("{m} total={n} warn+={w} {}", "!".repeat(*w)); }
    let reqs: Vec<Request> = entries.iter().filter(|e| e.component == "api").filter_map(|e| parse_request(e.message)).collect();
    let mut lat: Vec<u32> = reqs.iter().map(|r| r.ms).collect();
    lat.sort_unstable();
    println!("requests={} p50={} p90={} p99={} max={:?}", reqs.len(), percentile(&lat, 50.0), percentile(&lat, 90.0), percentile(&lat, 99.0), lat.last());
    let mut status_classes: HashMap<u16, Vec<&str>> = HashMap::new();
    for r in &reqs { status_classes.entry(r.status / 100 * 100).or_default().push(r.path); }
    let mut classes: Vec<_> = status_classes.iter().collect();
    classes.sort();
    for (c, paths) in classes { println!("{}xx: {:?}", c / 100, paths); }
    let mut by_endpoint: BTreeMap<(String, &str), Vec<u32>> = BTreeMap::new();
    for r in &reqs {
        let normalized: String = r.path.split('/').map(|seg| if seg.parse::<u64>().is_ok() { ":id" } else { seg }).collect::<Vec<_>>().join("/");
        by_endpoint.entry((normalized, r.method)).or_default().push(r.ms);
    }
    for ((path, method), times) in &by_endpoint {
        let avg = times.iter().sum::<u32>() as f32 / times.len() as f32;
        println!("{:<7}{:<14} n={} avg={:>6.1}ms", method, path, times.len(), avg);
    }
    let errors: Vec<String> = entries.iter().filter(|e| e.level == Level::Error).map(|e| format!("[{}] {}: {}", e.minute, e.component, e.message)).collect();
    println!("{}", errors.join("\n"));
    let slow = entries.iter().find(|e| e.message.contains("slow")).map(|e| e.message.split_whitespace().last().unwrap_or(""));
    println!("{:?}", slow);
    println!("{:?}", parse_line("2026-11-30T10:00:01Z TRACE x y"));
    println!("{:?}", parse_line(&lines[0]).map(|e| (e.minute, e.level, e.component)));
    Ok(())
}
