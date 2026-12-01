use std::fmt::Display;

trait Generator {
    fn values(&self) -> impl Iterator<Item = u32>;
    fn doubled(&self) -> impl Iterator<Item = u32> {
        self.values().map(|v| v * 2)
    }
    fn label(&self) -> impl Display;
}

struct Fixed {
    v: Vec<u32>,
}

struct Counter {
    n: u32,
}

struct Single(u32);

impl Generator for Fixed {
    fn values(&self) -> impl Iterator<Item = u32> {
        self.v.iter().copied()
    }
    fn label(&self) -> impl Display {
        format!("fixed[{}]", self.v.len())
    }
}

impl Generator for Counter {
    fn values(&self) -> impl Iterator<Item = u32> {
        0..self.n
    }
    fn doubled(&self) -> impl Iterator<Item = u32> {
        (0..self.n).map(|v| v + v).rev()
    }
    fn label(&self) -> impl Display {
        self.n
    }
}

impl Generator for Single {
    fn values(&self) -> impl Iterator<Item = u32> {
        std::iter::once(self.0).map(|v| v + 1)
    }
    fn label(&self) -> impl Display {
        'S'
    }
}

trait Scaler {
    fn scaler(&self) -> impl Fn(u32) -> u32;
}

impl Scaler for Counter {
    fn scaler(&self) -> impl Fn(u32) -> u32 {
        let n = self.n;
        move |x| x * n
    }
}

fn apply_twice<S: Scaler>(s: &S, x: u32) -> u32 {
    let f = s.scaler();
    f(f(x))
}

trait Shape {
    fn area(&self) -> f64;
    fn corners(&self) -> impl Iterator<Item = (i32, i32)>
    where
        Self: Sized,
    {
        std::iter::empty()
    }
}

struct Square(i32);
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        (self.0 * self.0) as f64
    }
    fn corners(&self) -> impl Iterator<Item = (i32, i32)> {
        let s = self.0;
        [(0, 0), (s, 0), (s, s), (0, s)].into_iter()
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0
    }
}

fn total<T: Generator>(t: &T) -> u32 {
    t.values().sum()
}

fn describe<T: Generator>(t: &T) -> String {
    let evens: Vec<u32> = t.values().map(|v| v * 3).filter(|v| v % 2 == 0).collect();
    format!("{} -> {:?} doubled {:?}", t.label(), evens, t.doubled().collect::<Vec<_>>())
}

fn main() {
    let f = Fixed { v: vec![3, 1, 4, 1, 5] };
    let c = Counter { n: 4 };
    let s = Single(41);
    println!("{} {} {}", total(&f), total(&c), total(&s));
    println!("{}", describe(&f));
    println!("{}", describe(&c));
    println!("{}", describe(&s));
    let direct: Vec<u32> = c.values().map(|v| v + 10).collect();
    println!("{:?} {}", direct, f.values().max().unwrap());
    println!("{} {}", f.label(), s.label());
    let scale = c.scaler();
    println!("{}", scale(5));
    let mut it = s.values();
    println!("{:?} {:?}", it.next(), it.next());
    println!("{:?}", f.doubled().take(2).collect::<Vec<_>>());
    println!("{}", apply_twice(&c, 2));
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2)), Box::new(Circle(1.5))];
    let areas: Vec<f64> = shapes.iter().map(|s| s.area()).collect();
    println!("{:?} {:?} {}", areas, Square(3).corners().last(), Circle(1.0).corners().count());
}
