struct Table { vals: [u16; 4] }
const fn get(t: &Table, i: usize) -> u16 { t.vals[i] }
const fn max_of(xs: &[u16]) -> u16 {
    let mut m = 0; let mut i = 0;
    while i < xs.len() { if xs[i] > m { m = xs[i]; } i += 1; }
    m
}
const T: Table = Table { vals: [3, 9, 2, 7] };
const M: u16 = max_of(&T.vals);
const G: u16 = get(&T, 3);
fn main() {
    let a = [0; M as usize];
    println!("{} {} {}", M, G, a.len());
}
