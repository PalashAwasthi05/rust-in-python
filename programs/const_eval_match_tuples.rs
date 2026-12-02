const fn grade(score: u32, bonus: bool) -> char {
    match (score, bonus) { (90..=100, _) | (85..=89, true) => 'A', (70..=89, _) => 'B', (_, true) => 'C', _ => 'F' }
}
const G: [char; 4] = [grade(95, false), grade(86, true), grade(72, false), grade(10, true)];
const fn opt_double(x: Option<u32>) -> Result<u32, &'static str> {
    if let Some(v) = x { if v > 100 { Err("too big") } else { Ok(v * 2) } } else { Err("none") }
}
const R: [Result<u32, &str>; 3] = [opt_double(Some(4)), opt_double(Some(500)), opt_double(None)];
const OK_LEN: usize = match opt_double(Some(3)) { Ok(v) => v as usize, Err(_) => 0 };
fn main() { println!("{:?} {:?} {}", G, R, [1; OK_LEN].len()); }
