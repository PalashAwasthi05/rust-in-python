use std::fs;
use std::os::unix::fs::{symlink, FileTypeExt, MetadataExt};
fn main() {
    let dir = std::env::temp_dir().join("probe_symlink_ft");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("t"), "x").unwrap();
    symlink(dir.join("t"), dir.join("l")).unwrap();
    let m = fs::symlink_metadata(dir.join("l")).unwrap();
    println!("{} {} {:?}", m.is_symlink(), m.file_type().is_fifo(), m.file_type());
    let p = format!("{:?}", m.permissions());
    println!("{}", p);
    let d = fs::metadata(&dir).unwrap();
    println!("{:?}", d.permissions().readonly());
    println!("{}", d.nlink() >= 2);
    let dev = fs::metadata("/dev/null").unwrap();
    println!("{} {}", dev.file_type().is_char_device(), format!("{:?}", dev.permissions()));
    let mut list: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap()).collect();
    list.sort_by_key(|e| e.file_name());
    for e in &list {
        println!("{:?} {:?}", e.file_name(), e.file_type().unwrap());
    }
    let ft = list[0].file_type().unwrap();
    println!("{}", ft == list[1].file_type().unwrap());
    fs::remove_dir_all(&dir).unwrap();
}
