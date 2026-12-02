// error: cannot borrow 'v' while 'v' is immutably borrowed
struct View<'a> { data: &'a [i32] }
fn make(data: &Vec<i32>) -> View<'_> { View { data } }
fn main() {
    let mut v = vec![1, 2];
    let view = make(&v);
    v.push(3);
    println!("{}", view.data.len());
}
