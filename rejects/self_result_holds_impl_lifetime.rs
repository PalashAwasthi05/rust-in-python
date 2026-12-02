// error: cannot borrow 's' while 's' is immutably borrowed
struct Cursor<'a> {
    rest: &'a str,
}

impl<'a> Cursor<'a> {
    fn new(rest: &'a str) -> Self {
        Cursor { rest }
    }
}

fn main() {
    let mut s = String::from("x");
    let c = Cursor::new(&s);
    s.clear();
    println!("{}", c.rest);
}
