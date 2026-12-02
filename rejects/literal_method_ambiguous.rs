// error: can't call method `pow` on ambiguous numeric type `\{integer\}`
fn main() {
    let x = 2;
    println!("{}", x.pow(3));
}
