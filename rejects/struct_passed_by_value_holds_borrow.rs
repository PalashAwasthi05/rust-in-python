// error: cannot read 's' while 's' is mutably borrowed
struct Holder<'a> { r: &'a mut String }
fn take(h: Holder) { h.r.push('x'); }
fn main() {
    let mut s = String::new();
    let h = Holder { r: &mut s };
    let len = s.len();
    take(h);
    println!("{len}");
}
