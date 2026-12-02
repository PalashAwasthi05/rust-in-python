use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

const TEXT: &str = "The quick brown fox jumps over the lazy dog.
The dog barks; the fox runs away!
A quick reaction: the dog's owner laughs.

Nothing else happens, but the fox is quick again.
";

#[derive(Debug, Default)]
struct Counts {
    lines: usize,
    words: usize,
    bytes: usize,
    chars: usize,
    longest_line: usize,
}

fn temp_path(tag: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("rip_real_wc_{}_{}.txt", tag, std::process::id()));
    p
}

fn write_input(path: &PathBuf) -> io::Result<()> {
    let mut f = File::create(path)?;
    for line in TEXT.lines() {
        writeln!(f, "{}", line)?;
    }
    f.flush()?;
    Ok(())
}

fn count(path: &PathBuf) -> io::Result<(Counts, HashMap<String, usize>)> {
    let reader = BufReader::new(File::open(path)?);
    let mut counts = Counts::default();
    let mut freq: HashMap<String, usize> = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        counts.lines += 1;
        counts.bytes += line.len() + 1;
        counts.chars += line.chars().count() + 1;
        counts.longest_line = counts.longest_line.max(line.len());
        for word in line.split_whitespace() {
            counts.words += 1;
            let cleaned: String = word
                .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
                .to_lowercase();
            if cleaned.is_empty() {
                continue;
            }
            *freq.entry(cleaned).or_insert(0) += 1;
        }
    }
    Ok((counts, freq))
}

fn main() -> io::Result<()> {
    let path = temp_path("in");
    write_input(&path)?;
    let meta = fs::metadata(&path)?;
    println!("file size: {} bytes", meta.len());

    let (counts, freq) = count(&path)?;
    println!("{:>6} {:>6} {:>6} {}", counts.lines, counts.words, counts.bytes, "input");
    println!("{:?}", counts);
    assert_eq!(counts.bytes as u64, meta.len());

    let mut top: Vec<(&String, &usize)> = freq.iter().collect();
    top.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    println!("top words:");
    for (i, (word, n)) in top.iter().take(6).enumerate() {
        println!("{:2}. {:<10}|{:>3} {}", i + 1, word, n, "*".repeat(**n));
    }

    let unique = freq.len();
    let singletons = freq.values().filter(|&&n| n == 1).count();
    println!("unique={} singletons={} ratio={:.3}", unique, singletons, singletons as f64 / unique as f64);

    let report = temp_path("report");
    {
        let mut out = io::BufWriter::new(File::create(&report)?);
        for (word, n) in &top {
            writeln!(out, "{word}\t{n}")?;
        }
    }
    let back = fs::read_to_string(&report)?;
    let first: Vec<&str> = back.lines().take(3).collect();
    println!("report head: {:?}", first);
    println!("report lines: {}", back.lines().count());

    fs::remove_file(&path)?;
    fs::remove_file(&report)?;
    println!("cleanup ok: {}", !path.exists() && !report.exists());
    match File::open(&path) {
        Ok(_) => println!("unexpected"),
        Err(e) => println!("reopen error kind: {:?}", e.kind()),
    }
    Ok(())
}
