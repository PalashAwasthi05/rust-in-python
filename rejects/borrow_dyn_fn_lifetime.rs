// error: cannot borrow 'v' while 'v' is immutably borrowed
fn first_of<'a>(v: &'a Vec<i32>) -> Box<dyn Fn() -> &'a i32 + 'a> {
    Box::new(move || &v[0])
}

fn main() {
    let mut v = vec![1];
    let f = first_of(&v);
    v.push(2);
    println!("{}", f());
}
