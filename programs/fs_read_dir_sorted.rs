use std::fs;
use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let root = std::env::temp_dir().join("rust_in_python_read_dir");
    if root.exists() { fs::remove_dir_all(&root)?; }
    fs::create_dir_all(root.join("sub/nested"))?;
    for name in ["zeta.txt", "alpha.rs", "Mid.md"] {
        fs::write(root.join(name), name.len().to_string())?;
    }
    fs::write(root.join("sub/inner.txt"), "x")?;
    let mut entries: Vec<PathBuf> = fs::read_dir(&root)?.map(|entry| entry.unwrap().path()).collect();
    entries.sort();
    for path in &entries {
        let meta = fs::metadata(path)?;
        let name = path.file_name().unwrap().to_string_lossy();
        println!("{:<10} dir={} file={} len={}", name, meta.is_dir(), meta.is_file(), if meta.is_file() { meta.len() } else { 0 });
    }
    let mut names: Vec<String> = fs::read_dir(root.join("sub"))?
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    println!("{:?}", names);
    let err = fs::remove_dir(root.join("sub")).unwrap_err();
    println!("{:?}", err.kind());
    fs::remove_dir_all(&root)?;
    println!("{}", root.exists());
    Ok(())
}
