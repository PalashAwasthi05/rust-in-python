use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::ffi::OsStr;
#[derive(Debug, Clone)]
struct Mine(i32);
#[derive(Debug)]
struct MineRef(i32);
impl std::borrow::Borrow<MineRef> for Mine { fn borrow(&self) -> &MineRef { Box::leak(Box::new(MineRef(self.0))) } }
impl std::borrow::ToOwned for MineRef { type Owned = Mine; fn to_owned(&self) -> Mine { Mine(self.0) } }
fn main() {
    let a: Cow<str> = Cow::Owned(String::from("abc"));
    let b: Cow<[i32]> = Cow::Owned(vec![1, 2]);
    let p: Cow<Path> = Cow::Owned(PathBuf::from("/x/y"));
    let o: Cow<OsStr> = Cow::Owned(OsStr::new("q").to_os_string());
    println!("{} {:?} {:?} {:?} {}", a.len(), b, p.file_name(), o, &*a);
    let m: Cow<MineRef> = Cow::Owned(Mine(4));
    println!("{:?}", m.0);
    let mut c: Cow<str> = Cow::Borrowed("hi");
    c.to_mut().push('!');
    println!("{}", c);
}
