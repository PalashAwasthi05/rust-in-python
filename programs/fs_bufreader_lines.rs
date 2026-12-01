use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join("rust_in_python_lines.txt");
    {
        let mut writer = BufWriter::new(File::create(&path)?);
        for (number, word) in ["one", "two", "three", "", "five"].iter().enumerate() {
            writeln!(writer, "{} {}", number + 1, word)?;
        }
        write!(writer, "no newline at end")?;
    }
    let reader = BufReader::new(File::open(&path)?);
    let mut longest = String::new();
    for line in reader.lines() {
        let line = line?;
        println!("[{}] {}", line.len(), line);
        if line.len() > longest.len() { longest = line; }
    }
    println!("longest: {}", longest);
    let mut reader = BufReader::new(File::open(&path)?);
    let mut line = String::new();
    while reader.read_line(&mut line)? > 0 {
        print!("{:?} ", line);
        line.clear();
    }
    println!();
    let words: usize = BufReader::new(File::open(&path)?).lines().map(|l| l.unwrap().split_whitespace().count()).sum();
    println!("words: {}", words);
    std::fs::remove_file(&path)?;
    Ok(())
}
