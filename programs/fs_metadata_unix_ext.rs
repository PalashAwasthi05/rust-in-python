use std::fs;
use std::os::unix::fs::{PermissionsExt, MetadataExt};
fn main() {
    let dir = std::env::temp_dir().join("probe_meta_debug");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join("a.txt");
    fs::write(&p, "hello").unwrap();
    let m = fs::metadata(&p).unwrap();
    println!("{:?}", m.permissions());
    println!("{:o}", m.permissions().mode());
    println!("{:?}", m.file_type());
    println!("{} {}", m.mode() & 0o777, m.size());
    println!("{}", m.ino() > 0);
    println!("{}", m.uid() == m.uid());
    let mut perms = m.permissions();
    perms.set_mode(0o600);
    fs::set_permissions(&p, perms).unwrap();
    println!("{:o}", fs::metadata(&p).unwrap().permissions().mode() & 0o777);
    let q = fs::Permissions::from_mode(0o755);
    println!("{:?} {}", q, q.readonly());
    for e in fs::read_dir(&dir).unwrap() {
        let e = e.unwrap();
        println!("{:?}", e.file_name());
        println!("{}", format!("{:?}", e).contains("a.txt"));
    }
    let modified = m.modified().unwrap();
    let age = modified.elapsed().unwrap();
    println!("{}", age.as_secs() < 100);
    let since = modified.duration_since(std::time::UNIX_EPOCH).unwrap();
    println!("{}", since.as_secs() > 1_600_000_000);
    println!("{}", m.accessed().is_ok());
    println!("{}", m.created().is_ok());
    let s = format!("{:?}", m);
    println!("{}", s.starts_with("Metadata { file_type: FileType { is_file: true"));
    println!("{}", s.contains("len: 5"));
    fs::remove_dir_all(&dir).unwrap();
}
