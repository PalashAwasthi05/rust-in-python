// error: borrowed value 's' does not live long enough \(still used through 'r'\)
fn main() {
    let r: &String;
    {
        let s = String::from("hi");
        let holder = (1, &s);
        r = holder.1;
    }
    println!("{r}");
}
