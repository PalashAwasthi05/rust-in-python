fn checked_mean(values: &[i8]) -> i8 {
    let mut acc: i8 = 0;
    for &v in values {
        acc += v;
    }
    acc / values.len() as i8
}

fn invert(values: &mut [i8]) {
    for v in values.iter_mut() {
        *v = -*v;
    }
}

fn main() {
    let mut small = [10i8, -20, 30];
    println!("mean {}", checked_mean(&small));
    invert(&mut small);
    println!("inverted {:?}", small);
    let mut edge = [i8::MAX, i8::MIN, 0];
    print!("inverting {:?} ... ", edge);
    invert(&mut edge);
    println!("done {:?}", edge);
}
