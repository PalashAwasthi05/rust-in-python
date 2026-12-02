use std::fmt;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point { x: self.x - o.x, y: self.y - o.y }
    }
}

impl Neg for Point {
    type Output = Point;
    fn neg(self) -> Point {
        Point { x: -self.x, y: -self.y }
    }
}

impl Mul<i32> for Point {
    type Output = Point;
    fn mul(self, k: i32) -> Point {
        Point { x: self.x * k, y: self.y * k }
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, o: Point) {
        self.x += o.x;
        self.y += o.y;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Millimeters(u32);
#[derive(Debug, Clone, Copy)]
struct Meters(u32);

impl Add<Meters> for Millimeters {
    type Output = Millimeters;
    fn add(self, other: Meters) -> Millimeters {
        Millimeters(self.0 + (other.0 * 1000))
    }
}

impl Add for Millimeters {
    type Output = Millimeters;
    fn add(self, other: Millimeters) -> Millimeters {
        Millimeters(self.0 + other.0)
    }
}

trait Pilot {
    fn fly(&self);
    fn name() -> String;
}

trait Wizard {
    fn fly(&self);
    fn name() -> String;
}

struct Human;

impl Pilot for Human {
    fn fly(&self) {
        println!("This is your captain speaking.");
    }
    fn name() -> String {
        String::from("Captain")
    }
}

impl Wizard for Human {
    fn fly(&self) {
        println!("Up!");
    }
    fn name() -> String {
        String::from("Merlin")
    }
}

impl Human {
    fn fly(&self) {
        println!("*waving arms furiously*");
    }
    fn name() -> String {
        String::from("Human")
    }
}

trait Animal {
    fn baby_name() -> String;
}

struct Dog;

impl Dog {
    fn baby_name() -> String {
        String::from("Spot")
    }
}

impl Animal for Dog {
    fn baby_name() -> String {
        String::from("puppy")
    }
}

trait OutlinePrint: fmt::Display {
    fn outline_print(&self) {
        let output = self.to_string();
        let len = output.chars().count();
        println!("{}", "*".repeat(len + 4));
        println!("*{}*", " ".repeat(len + 2));
        println!("* {output} *");
        println!("*{}*", " ".repeat(len + 2));
        println!("{}", "*".repeat(len + 4));
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl OutlinePrint for Point {}

struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

impl std::ops::Deref for Wrapper {
    type Target = Vec<String>;
    fn deref(&self) -> &Vec<String> {
        &self.0
    }
}

trait Container {
    type Item;
    fn get(&self, i: usize) -> Option<&Self::Item>;
    fn first(&self) -> Option<&Self::Item> {
        self.get(0)
    }
    fn size(&self) -> usize;
}

impl Container for Wrapper {
    type Item = String;
    fn get(&self, i: usize) -> Option<&String> {
        self.0.get(i)
    }
    fn size(&self) -> usize {
        self.0.len()
    }
}

fn describe<C: Container>(c: &C) -> String
where
    C::Item: fmt::Debug,
{
    format!("{} items, first={:?}", c.size(), c.first())
}

fn main() {
    let p = Point { x: 1, y: 0 } + Point { x: 2, y: 3 };
    println!("{:?} {}", p, p == Point { x: 3, y: 3 });
    let mut q = -p * 3 - Point { x: 1, y: 1 };
    q += Point { x: 100, y: 100 };
    println!("{q} {q:?}");
    let total = Millimeters(500) + Meters(2) + Millimeters(25);
    println!("{:?} {}", total, total > Millimeters(2500));
    let person = Human;
    Pilot::fly(&person);
    Wizard::fly(&person);
    person.fly();
    <Human as Wizard>::fly(&person);
    println!("{} {} {}", Human::name(), <Human as Pilot>::name(), <Human as Wizard>::name());
    println!("A baby dog is called a {}", Dog::baby_name());
    println!("A baby dog is called a {}", <Dog as Animal>::baby_name());
    p.outline_print();
    Point { x: -10, y: 2000 }.outline_print();
    let w = Wrapper(vec![String::from("hello"), String::from("world")]);
    println!("w = {w}, len via deref = {}, upper = {:?}", w.len(), w.iter().map(|s| s.to_uppercase()).collect::<Vec<_>>());
    println!("{}", describe(&w));
    println!("{}", describe(&Wrapper(vec![])));
    let points = [Point { x: 1, y: 1 }, Point { x: 2, y: 2 }, Point { x: 3, y: 3 }];
    let sum = points.iter().fold(Point { x: 0, y: 0 }, |acc, &p| acc + p);
    println!("{sum} {:>12}|{:<12}|", format!("{sum}"), sum.to_string());
    let add_fn: fn(Point, Point) -> Point = Add::add;
    println!("{}", add_fn(p, p));
    let strs: Vec<String> = points.iter().map(ToString::to_string).collect();
    println!("{}", strs.join(" -> "));
}
