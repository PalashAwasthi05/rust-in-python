use std::path::{Component, Path, PathBuf};
use std::ffi::OsStr;

fn main() {
    let p = Path::new("/usr/local/lib/libfoo.so.1");
    println!("{:?} {}", p, p.display());
    println!("{:?} {:?} {:?} {:?}", p.parent(), p.file_name(), p.file_stem(), p.extension());
    println!("{} {}", p.is_absolute(), p.is_relative());
    for c in p.components() { print!("{:?} ", c); }
    println!();
    println!("{:?}", p.components());
    let mut buf = PathBuf::from("/tmp");
    buf.push("dir");
    buf.push("file.txt");
    println!("{:?}", buf);
    buf.set_extension("rs");
    println!("{:?} {}", buf, buf.display());
    buf.set_file_name("other.md");
    println!("{:?}", buf);
    println!("{}", buf.pop());
    println!("{:?}", buf);
    buf.push("/abs");
    println!("{:?}", buf);
    let joined = Path::new("a").join("b").join("c.tar.gz");
    println!("{:?} {:?} {:?}", joined, joined.file_stem(), joined.extension());
    println!("{:?}", joined.with_extension("zip"));
    println!("{:?}", joined.with_file_name("d"));
    for s in ["", "/", ".", "..", "./a", "a/./b", "a//b/", "/foo/..", ".bashrc", "foo.", "a/b/."] {
        let p = Path::new(s);
        println!("{:?}: parent={:?} name={:?} stem={:?} ext={:?} comps={:?}", s, p.parent(), p.file_name(), p.file_stem(), p.extension(), p.components().collect::<Vec<_>>());
    }
    println!("{}", Path::new("a/b") == Path::new("a//b/"));
    println!("{}", PathBuf::from("x/y") == PathBuf::from("x/./y"));
    println!("{}", Path::new("/etc/passwd").starts_with("/etc"));
    println!("{}", Path::new("/etc/passwd").ends_with("passwd"));
    println!("{:?}", Path::new("/etc/passwd").strip_prefix("/etc"));
    println!("{:?}", Path::new("/etc/passwd").strip_prefix("/usr"));
    println!("{:?}", Path::new("/a/b/c").ancestors().collect::<Vec<_>>());
    println!("{:?}", Path::new("a/b").to_str());
    println!("{}", Path::new("a/b").to_string_lossy());
    let s = String::from("from/string");
    let q: &Path = s.as_ref();
    println!("{:?}", q);
    let owned: PathBuf = q.to_path_buf();
    println!("{:?}", owned.file_name().unwrap());
    println!("{}", owned.extension().is_none());
    let collected: PathBuf = ["usr", "share", "doc"].iter().collect();
    println!("{:?}", collected);
    let mut v = vec![PathBuf::from("b"), PathBuf::from("a/z"), PathBuf::from("a")];
    v.sort();
    println!("{:?}", v);
    match Path::new("/x").components().next() { Some(Component::RootDir) => println!("root"), _ => println!("other") }
    println!("{}", Path::new("x.txt").extension() == Some(OsStr::new("txt")));
    println!("{}", Path::new("x.txt").extension().unwrap() == "txt");
    println!("{:>12}|", Path::new("pad").display());
    let parts: Vec<&OsStr> = Path::new("/a/b").iter().collect();
    println!("{:?}", parts);
    let into: PathBuf = "into".into();
    println!("{:?}", into);
    println!("{}", Path::new("/").parent().is_none());
}
