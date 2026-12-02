use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, ErrorKind, Read, Seek, SeekFrom, Write};

fn main() -> io::Result<()> {
    let dir = env::temp_dir().join("rip_fs_probe_dir");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir)?;
    let path = dir.join("notes.txt");
    fs::write(&path, "first line\nsecond line\n")?;
    println!("{:?}", fs::read_to_string(&path)?);
    {
        let mut file = OpenOptions::new().append(true).open(&path)?;
        writeln!(file, "third line")?;
        file.write_all(b"fourth")?;
    }
    let text = fs::read_to_string(&path)?;
    println!("{}", text);
    println!("len={} bytes={}", fs::metadata(&path)?.len(), fs::read(&path)?.len());
    let reader = BufReader::new(File::open(&path)?);
    for (i, line) in reader.lines().enumerate() {
        println!("{}: {}", i, line?);
    }
    let mut reader = BufReader::new(File::open(&path)?);
    let mut first = String::new();
    let n = reader.read_line(&mut first)?;
    println!("{} {:?}", n, first);
    {
        let mut writer = BufWriter::new(File::create(dir.join("out.txt"))?);
        for i in 0..3 { writeln!(writer, "row {}", i)?; }
    }
    println!("{:?}", fs::read_to_string(dir.join("out.txt"))?);
    let mut f = File::open(&path)?;
    f.seek(SeekFrom::Start(6))?;
    let mut buf = [0u8; 4];
    f.read_exact(&mut buf)?;
    println!("{:?}", std::str::from_utf8(&buf).unwrap());
    let err = File::open(dir.join("missing.txt")).unwrap_err();
    println!("{} | {:?} | {:?}", err, err, err.kind());
    let err = fs::create_dir(&dir).unwrap_err();
    println!("{} | {:?}", err, err.kind());
    let err = OpenOptions::new().write(true).create_new(true).open(&path).unwrap_err();
    println!("{:?}", err.kind());
    let err = fs::remove_dir(&dir).unwrap_err();
    println!("{:?}", err.kind());
    let err = fs::read_to_string(&dir).unwrap_err();
    println!("{} {:?}", err, err.kind());
    let err = OpenOptions::new().open(&path).unwrap_err();
    println!("{} {:?}", err, err.kind());
    fs::create_dir_all(dir.join("a/b/c"))?;
    fs::write(dir.join("a/b/c/deep.txt"), [1u8, 2, 3])?;
    fs::copy(&path, dir.join("copy.txt"))?;
    fs::rename(dir.join("copy.txt"), dir.join("moved.txt"))?;
    println!("{} {}", dir.join("copy.txt").exists(), dir.join("moved.txt").is_file());
    println!("{} {}", dir.join("a").is_dir(), fs::metadata(dir.join("a"))?.is_dir());
    let mut names: Vec<String> = fs::read_dir(&dir)?
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    println!("{:?}", names);
    let mut paths: Vec<std::path::PathBuf> = fs::read_dir(&dir)?.map(|e| e.map(|e| e.path())).collect::<Result<Vec<_>, io::Error>>()?;
    paths.sort();
    for p in &paths { println!("{}", p.strip_prefix(&dir).unwrap().display()); }
    fs::remove_file(dir.join("moved.txt"))?;
    println!("{}", dir.join("moved.txt").exists());
    let err = fs::remove_file(dir.join("moved.txt")).unwrap_err();
    println!("{}", err);
    let mut s = String::new();
    File::open(&path)?.read_to_string(&mut s)?;
    println!("{}", s.len());
    fs::remove_dir_all(&dir)?;
    println!("{}", dir.exists());
    match fs::metadata(&dir) {
        Err(e) if e.kind() == ErrorKind::NotFound => println!("gone"),
        _ => println!("still here"),
    }
    Ok(())
}
