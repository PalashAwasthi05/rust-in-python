// error: reference does not live for 'static
fn keep<T>(t: T) -> usize where T: 'static { std::mem::size_of_val(&t) }
fn main() { let s = String::new(); println!("{}", keep(Some(&s))); }
