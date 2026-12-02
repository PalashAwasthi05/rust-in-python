// error: no method 'collect' for std::iter::Map
fn main() {
    let mut total = 0;
    let mut running = |x: i32| { total += x; total };
    let sums: Vec<i32> = (1..4).map(&running).collect();
    println!("{:?}", sums);
}
