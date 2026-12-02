// error: cannot borrow 'v' while 'v' is mutably borrowed
struct Cursor<'a> { items: &'a mut Vec<i32> }

fn main() {
    let mut v = vec![1];
    let r = &mut v;
    let c = Cursor { items: r };
    r.push(2);
    c.items.push(3);
}
