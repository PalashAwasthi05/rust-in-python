// error: borrowed value 'v' does not live long enough
fn main() {
    let it;
    {
        let v = vec![1];
        it = v.iter();
    }
    println!("{}", it.count());
}
