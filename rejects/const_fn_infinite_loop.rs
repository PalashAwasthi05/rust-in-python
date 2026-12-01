// error: constant evaluation is taking a long time
const fn spin() -> u32 {
    let mut i = 0;
    loop {
        i += 1;
        if i == 0 {
            break;
        }
    }
    i
}
const S: u32 = spin();
fn main() {
    println!("start");
    println!("{}", S);
}
