// error: cannot borrow 's' while 's' is mutably borrowed
fn main() {
    let mut s = String::from("a");
    let opt = Some(&mut s);
    s.push('b');
    if let Some(m) = opt { m.push('c'); }
}
