use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

fn describe(path: &Path) -> io::Result<String> {
    let meta = fs::metadata(path)?;
    let kind = if meta.is_file() { "file" } else if meta.is_dir() { "dir" } else { "other" };
    Ok(format!("{} {} len={} mode={:o} ro={}", path.file_name().unwrap().to_string_lossy(), kind, meta.len(),
               meta.permissions().mode() & 0o777, meta.permissions().readonly()))
}

fn main() -> io::Result<()> {
    let base: PathBuf = std::env::temp_dir().join(format!("real_fs_metadata_{}", std::process::id()));
    if base.exists() { fs::remove_dir_all(&base)?; }
    fs::create_dir_all(base.join("logs"))?;
    let log = base.join("logs").join("app.log");
    {
        let mut f = File::create(&log)?;
        for i in 0..5 {
            writeln!(f, "{:>3} level={} msg=event-{}", i, if i % 2 == 0 { "INFO" } else { "WARN" }, i * i)?;
        }
        f.flush()?;
    }
    fs::set_permissions(&log, fs::Permissions::from_mode(0o644))?;
    println!("{}", describe(&log)?);
    let mut perms = fs::metadata(&log)?.permissions();
    perms.set_mode(0o640);
    fs::set_permissions(&log, perms)?;
    println!("{}", describe(&log)?);
    let mut perms = fs::metadata(&log)?.permissions();
    perms.set_readonly(true);
    fs::set_permissions(&log, perms.clone())?;
    println!("{} mode={:o}", describe(&log)?, perms.mode() & 0o777);
    perms.set_mode(0o644);
    fs::set_permissions(&log, perms)?;
    let mut f = OpenOptions::new().append(true).open(&log)?;
    f.write_all(b"  5 level=ERROR msg=disk\n")?;
    drop(f);

    let reader = BufReader::new(File::open(&log)?);
    let mut levels = std::collections::BTreeMap::new();
    for line in reader.lines() {
        let line = line?;
        if let Some(level) = line.split_whitespace().find_map(|w| w.strip_prefix("level=")) {
            *levels.entry(level.to_string()).or_insert(0u32) += 1;
        }
    }
    println!("levels {:?}", levels);

    let mut f = File::open(&log)?;
    let end = f.seek(SeekFrom::End(0))?;
    f.seek(SeekFrom::Start(end - 5))?;
    let mut tail = String::new();
    f.read_to_string(&mut tail)?;
    println!("size {} tail {:?}", end, tail);
    f.seek(SeekFrom::Current(-10))?;
    let mut buf = [0u8; 4];
    f.read_exact(&mut buf)?;
    println!("bytes {:?} -> {:?}", buf, std::str::from_utf8(&buf));

    let copy = base.join("copy.log");
    let n = fs::copy(&log, &copy)?;
    println!("copied {} bytes, same len {}", n, fs::metadata(&copy)?.len() == fs::metadata(&log)?.len());
    fs::rename(&copy, base.join("renamed.txt"))?;
    println!("copy exists {} renamed exists {}", copy.exists(), base.join("renamed.txt").is_file());
    let missing = base.join("nope.txt");
    match fs::read_to_string(&missing) {
        Ok(_) => println!("??"),
        Err(e) => println!("error kind {:?}: {}", e.kind(), e),
    }
    println!("dir meta is_dir {}", fs::metadata(base.join("logs"))?.is_dir());
    println!("ext {:?} stem {:?} parent ends with logs {}", log.extension(), log.file_stem(),
             log.parent().map_or(false, |p| p.ends_with("logs")));
    let rel = log.strip_prefix(&base).unwrap();
    println!("relative {}", rel.display());
    let comps: Vec<_> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    println!("components {:?}", comps);
    let mut pb = PathBuf::from("a/b/c.tar.gz");
    pb.set_extension("zip");
    println!("{} {:?}", pb.display(), pb.with_file_name("d.txt"));
    fs::write(base.join("data.bin"), [1u8, 2, 3, 255])?;
    println!("{:?}", fs::read(base.join("data.bin"))?);
    fs::remove_file(base.join("data.bin"))?;
    println!("remove again: {:?}", fs::remove_file(base.join("data.bin")).map_err(|e| e.kind()));
    fs::remove_dir_all(&base)?;
    println!("cleaned up: {}", !base.exists());
    Ok(())
}
