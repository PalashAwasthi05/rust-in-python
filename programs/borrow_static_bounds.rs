use std::sync::Arc;
fn keep<T: 'static + std::fmt::Debug>(t: T) -> String { format!("{t:?}") }
fn run<F: FnOnce() -> String + 'static>(f: F) -> String { f() }
static GREETING: &str = "hi";
fn main() {
    let s = String::from("owned");
    let shared = Arc::new(vec![1, 2]);
    let copy = shared.clone();
    println!("{}", keep("literal"));
    println!("{}", keep(s.clone()));
    println!("{}", keep(Some(GREETING)));
    println!("{}", run(move || format!("{s} {copy:?}")));
    let handle = std::thread::spawn(move || shared.len());
    println!("{}", handle.join().unwrap());
    let numbers = vec![1, 2, 3];
    let total = std::thread::scope(|scope| scope.spawn(|| numbers.iter().sum::<i32>()).join().unwrap());
    println!("{total} {}", numbers.len());
    let text: &'static str = "static text";
    let h = std::thread::spawn(move || text.len());
    println!("{}", h.join().unwrap());
}
