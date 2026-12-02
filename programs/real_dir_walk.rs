use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
struct Stats {
    files: usize,
    dirs: usize,
    bytes: u64,
    by_ext: std::collections::BTreeMap<String, usize>,
}

fn walk(dir: &Path, depth: usize, stats: &mut Stats, out: &mut Vec<String>) -> io::Result<()> {
    let mut entries: Vec<fs::DirEntry> = fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let ft = entry.file_type()?;
        let name = entry.file_name().into_string().unwrap();
        if ft.is_dir() {
            stats.dirs += 1;
            out.push(format!("{}{}/", "  ".repeat(depth), name));
            walk(&entry.path(), depth + 1, stats, out)?;
        } else {
            let len = entry.metadata()?.len();
            stats.files += 1;
            stats.bytes += len;
            let ext = Path::new(&name).extension().and_then(|e| e.to_str()).unwrap_or("<none>").to_string();
            *stats.by_ext.entry(ext).or_default() += 1;
            out.push(format!("{}{} ({} B)", "  ".repeat(depth), name, len));
        }
    }
    Ok(())
}

fn find(dir: &Path, pred: &dyn Fn(&Path) -> bool, acc: &mut Vec<PathBuf>) -> io::Result<()> {
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() { find(&p, pred, acc)?; } else if pred(&p) { acc.push(p); }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join(format!("real_dir_walk_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let layout = [
        ("src/main.rs", "fn main() {}\n"),
        ("src/lib.rs", "pub mod util;\n"),
        ("src/util/mod.rs", "pub fn helper() -> u32 { 42 }\n"),
        ("src/util/strings.rs", ""),
        ("docs/README.md", "# Title\n\nSome text here.\n"),
        ("docs/img/logo.svg", "<svg/>"),
        ("Cargo.toml", "[package]\nname = \"demo\"\n"),
        (".gitignore", "target\n"),
        ("data/a.csv", "x,y\n1,2\n3,4\n"),
        ("data/b.csv", "x,y\n"),
    ];
    for (rel, contents) in layout.iter() {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap())?;
        fs::write(&p, contents)?;
    }
    fs::create_dir(root.join("empty"))?;
    println!("create existing: {:?}", fs::create_dir(root.join("empty")).map_err(|e| e.kind()));

    let mut stats = Stats::default();
    let mut lines = vec![];
    walk(&root, 0, &mut stats, &mut lines)?;
    for l in &lines { println!("{l}"); }
    println!("{:#?}", stats);

    let mut rust_files = vec![];
    find(&root, &|p| p.extension().map_or(false, |e| e == "rs"), &mut rust_files)?;
    let mut rel: Vec<String> = rust_files.iter().map(|p| p.strip_prefix(&root).unwrap().display().to_string()).collect();
    rel.sort();
    println!("rust files: {:?}", rel);

    let mut csv_total = 0;
    let mut csvs: Vec<_> = fs::read_dir(root.join("data"))?.map(|e| e.unwrap().path()).collect();
    csvs.sort();
    for p in &csvs {
        let text = fs::read_to_string(p)?;
        let rows = text.lines().skip(1).filter(|l| !l.is_empty()).count();
        let sum: i32 = text.lines().skip(1).flat_map(|l| l.split(',')).map(|v| v.parse::<i32>().unwrap()).sum();
        csv_total += rows;
        println!("{}: rows={} sum={}", p.file_name().unwrap().to_str().unwrap(), rows, sum);
    }
    println!("csv rows {csv_total}");
    let largest = lines.iter().filter_map(|l| {
        let start = l.rfind('(')?;
        let n: u64 = l[start + 1..].trim_end_matches(" B)").parse().ok()?;
        Some((n, l.trim()))
    }).max();
    println!("largest {:?}", largest);
    println!("remove non-empty dir: {:?}", fs::remove_dir(root.join("src")).is_err());
    fs::remove_dir(root.join("empty"))?;
    fs::remove_dir_all(&root)?;
    println!("exists after cleanup: {}", root.exists());
    Ok(())
}
