use std::ops::{Add, Mul};
use std::time::Duration;

trait Show {
    fn show(&self) -> String;
}
impl Show for i32 {
    fn show(&self) -> String {
        format!("i32 {}", self)
    }
}
impl Show for u8 {
    fn show(&self) -> String {
        format!("u8 {}", self)
    }
}
impl Show for f64 {
    fn show(&self) -> String {
        format!("f64 {}", self)
    }
}
impl Show for f32 {
    fn show(&self) -> String {
        format!("f32 {}", self)
    }
}

fn go<T: Show>(t: T) -> String {
    t.show()
}

fn scale<T: Mul<Output = T>>(x: T, k: T) -> T {
    x * k
}

fn add_all<T: Add<Output = T> + Default + Copy>(xs: &[T]) -> T {
    xs.iter().fold(T::default(), |a, &b| a + b)
}

#[derive(Debug, Clone, Copy)]
struct P<T> {
    x: T,
}

impl<T: Mul<Output = T> + Copy> Mul<T> for P<T> {
    type Output = P<T>;
    fn mul(self, k: T) -> P<T> {
        P { x: self.x * k }
    }
}

struct Meters(f64);

impl PartialEq<Meters> for f64 {
    fn eq(&self, other: &Meters) -> bool {
        *self == other.0
    }
}

fn main() {
    println!("{} | {}", go(5), go(5.0));
    let x = 300;
    println!("{} {}", x.show(), std::mem::size_of_val(&x));
    println!("{} {}", scale(3, 4), std::mem::size_of_val(&scale(3, 4)));
    println!("{}", scale(1.5, 2.0));
    println!("{} {}", add_all(&[1, 2, 3]), std::mem::size_of_val(&add_all(&[1, 2, 3])));
    let p = P { x: -1 };
    println!("{:?} {}", p * 3, std::mem::size_of_val(&p));
    println!("{:?} {:?}", 3 * Duration::from_millis(100), Duration::from_millis(100) * 3);
    let n = 4;
    println!("{:?}", n * Duration::from_secs(2));
    let total: Duration = (1..=3).map(|i| i * Duration::from_millis(10)).sum();
    println!("{:?}", total);
    let k = 2;
    let m = k * 7;
    println!("{} {}", m, std::mem::size_of_val(&m));
    println!("{}", 2.5 == Meters(2.5));
    let (a, b): (Vec<_>, Vec<_>) = vec![(1, "x"), (2, "y")].into_iter().unzip();
    println!("{:?} {:?} {}", a, b, std::mem::size_of_val(&a[0]));
}
