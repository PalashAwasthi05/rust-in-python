const fn find(xs: &[i32], target: i32) -> Option<usize> {
    let mut i = 0;
    while i < xs.len() {
        if xs[i] == target { return Some(i); }
        i += 1;
    }
    None
}
const XS: [i32; 5] = [4, 8, 15, 16, 23];
const IDX: usize = match find(&XS, 16) { Some(i) => i, None => 99 };
const MISSING: Option<usize> = find(&XS, 42);
fn main() {
    let a = [0u8; IDX];
    println!("{} {:?} {}", IDX, MISSING, a.len());
}
