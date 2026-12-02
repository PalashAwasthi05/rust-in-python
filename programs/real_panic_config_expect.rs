use std::collections::HashMap;

#[derive(Debug)]
struct Settings {
    threads: usize,
    name: String,
    ratio: f32,
}

fn parse(text: &str) -> HashMap<&str, &str> {
    text.lines()
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim(), v.trim()))
        .collect()
}

fn settings(map: &HashMap<&str, &str>) -> Settings {
    Settings {
        threads: map.get("threads").map(|v| v.parse().expect("threads must be a number")).unwrap_or(1),
        name: map.get("name").copied().unwrap_or("anon").to_string(),
        ratio: map["ratio"].parse().expect("ratio must be a float"),
    }
}

fn main() {
    let good = parse("threads: 8\nname: fast\nratio: 0.75");
    println!("{:?}", settings(&good));
    let partial = parse("ratio: 1e-3\nignored line\nname : spaced ");
    println!("{:?}", settings(&partial));
    let bad = parse("threads: many\nratio: 2");
    println!("parsing bad config...");
    let s = settings(&bad);
    println!("{:?}", s);
}
