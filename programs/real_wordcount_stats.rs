use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{BufRead, Cursor, Read, Seek, SeekFrom, Write};

fn histogram(words: &[String]) -> BTreeMap<usize, usize> {
    let mut by_len = BTreeMap::new();
    for w in words {
        *by_len.entry(w.chars().count()).or_default() += 1;
    }
    by_len
}

fn main() {
    let dir = std::env::temp_dir().join(format!("rip_real_wcstats_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("mkdir");
    let path = dir.join("poem.txt");
    let poem = "Tyger Tyger, burning bright,\nIn the forests of the night;\nWhat immortal hand or eye,\nCould frame thy fearful symmetry?\n\nIn what distant deeps or skies.\nBurnt the fire of thine eyes?\n";
    fs::write(&path, poem).unwrap();

    let mut file = fs::OpenOptions::new().read(true).append(true).open(&path).unwrap();
    file.write_all(b"On what wings dare he aspire?\n").unwrap();
    file.seek(SeekFrom::Start(0)).unwrap();
    let mut content = String::new();
    let n = file.read_to_string(&mut content).unwrap();
    println!("read {} bytes, {} lines", n, content.lines().count());

    let blank = content.lines().filter(|l| l.trim().is_empty()).count();
    println!("blank lines: {}", blank);

    let words: Vec<String> = content
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_ascii_lowercase())
        .collect();
    println!("words: {}", words.len());

    let mut freq: HashMap<&str, u32> = HashMap::new();
    for w in &words {
        *freq.entry(w.as_str()).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = freq.into_iter().collect();
    sorted.sort_unstable_by(|(wa, ca), (wb, cb)| cb.cmp(ca).then(wa.cmp(wb)));
    for (w, c) in sorted.iter().take(5) {
        println!("{w:>10} {c}");
    }

    for (len, count) in &histogram(&words) {
        println!("len {:2}: {:<12} ({})", len, "#".repeat(*count), count);
    }
    let longest = words.iter().max_by_key(|w| (w.len(), std::cmp::Reverse(w.as_str()))).unwrap();
    println!("longest: {longest}");
    let avg = words.iter().map(|w| w.len()).sum::<usize>() as f64 / words.len() as f64;
    println!("avg word len: {avg:.4}");

    let cursor = Cursor::new(content.as_bytes());
    let mut total = 0;
    for (i, line) in cursor.lines().enumerate() {
        let line = line.unwrap();
        let caps = line.chars().filter(char::is_ascii_uppercase).count();
        total += caps;
        if caps > 0 {
            println!("line {:>2} caps={} first={:?}", i + 1, caps, line.split(' ').next());
        }
    }
    println!("total caps {}", total);

    let mut buf = Vec::new();
    let mut c2 = Cursor::new(content.as_bytes());
    let mut chunks = 0;
    loop {
        buf.clear();
        let got = c2.read_until(b',', &mut buf).unwrap();
        if got == 0 {
            break;
        }
        chunks += 1;
    }
    println!("comma chunks: {}", chunks);

    fs::remove_dir_all(&dir).unwrap();
    println!("dir exists after cleanup: {}", dir.exists());
}
