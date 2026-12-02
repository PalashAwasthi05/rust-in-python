use std::fmt;

struct Sheep {
    naked: bool,
    name: &'static str,
}

trait Animal {
    fn new(name: &'static str) -> Self;
    fn name(&self) -> &'static str;
    fn noise(&self) -> &'static str;
    fn talk(&self) {
        println!("{} says {}", self.name(), self.noise());
    }
}

impl Sheep {
    fn is_naked(&self) -> bool {
        self.naked
    }
    fn shear(&mut self) {
        if self.is_naked() {
            println!("{} is already naked...", self.name());
        } else {
            println!("{} gets a haircut!", self.name);
            self.naked = true;
        }
    }
}

impl Animal for Sheep {
    fn new(name: &'static str) -> Sheep {
        Sheep { name, naked: false }
    }
    fn name(&self) -> &'static str {
        self.name
    }
    fn noise(&self) -> &'static str {
        if self.is_naked() { "baaaaah?" } else { "baaaaah!" }
    }
    fn talk(&self) {
        println!("{} pauses briefly... {}", self.name, self.noise());
    }
}

struct Fibonacci {
    curr: u32,
    next: u32,
}

impl Iterator for Fibonacci {
    type Item = u32;
    fn next(&mut self) -> Option<Self::Item> {
        let current = self.curr;
        self.curr = self.next;
        self.next = current.checked_add(self.next)?;
        Some(current)
    }
}

fn fibonacci() -> Fibonacci {
    Fibonacci { curr: 0, next: 1 }
}

fn combine_vecs(v: Vec<i32>, u: Vec<i32>) -> impl Iterator<Item = i32> {
    v.into_iter().chain(u.into_iter()).cycle()
}

fn double_positives<'a>(numbers: &'a Vec<i32>) -> impl Iterator<Item = i32> + 'a {
    numbers.iter().filter(|x| x > &&0).map(|x| x * 2)
}

#[derive(Debug, Clone, Copy)]
struct Unit;

#[derive(Clone, Debug)]
struct Pair(Box<i32>, Box<i32>);

trait Person {
    fn name(&self) -> String;
}

trait Student: Person {
    fn university(&self) -> String;
}

trait Programmer {
    fn fav_language(&self) -> String;
}

trait CompSciStudent: Programmer + Student {
    fn git_username(&self) -> String;
}

fn comp_sci_student_greeting(student: &dyn CompSciStudent) -> String {
    format!(
        "My name is {} and I attend {}. My favorite language is {}. My Git username is {}",
        student.name(),
        student.university(),
        student.fav_language(),
        student.git_username()
    )
}

struct Grad;
impl Person for Grad {
    fn name(&self) -> String {
        "Ada".into()
    }
}
impl Student for Grad {
    fn university(&self) -> String {
        "MIT".into()
    }
}
impl Programmer for Grad {
    fn fav_language(&self) -> String {
        "Rust".into()
    }
}
impl CompSciStudent for Grad {
    fn git_username(&self) -> String {
        "ada_l".into()
    }
}

trait UsernameWidget {
    fn get(&self) -> String;
}

trait AgeWidget {
    fn get(&self) -> u8;
}

struct Form {
    username: String,
    age: u8,
}

impl UsernameWidget for Form {
    fn get(&self) -> String {
        self.username.clone()
    }
}

impl AgeWidget for Form {
    fn get(&self) -> u8 {
        self.age
    }
}

struct Celsius(f64);

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}

impl PartialEq<f64> for Celsius {
    fn eq(&self, other: &f64) -> bool {
        self.0 == *other
    }
}

fn main() {
    let mut dolly: Sheep = Animal::new("Dolly");
    dolly.talk();
    dolly.shear();
    dolly.talk();
    dolly.shear();
    println!("first 10 fibs: {:?}", fibonacci().take(10).collect::<Vec<_>>());
    println!("skip 40: {:?}", fibonacci().skip(40).collect::<Vec<_>>());
    println!("count until overflow: {}", fibonacci().count());
    let mut sequence = 0..3;
    println!("{:?} {:?} {:?} {:?}", sequence.next(), sequence.next(), sequence.next(), sequence.next());
    let v1 = vec![1, 2, 3];
    let v2 = vec![4, 5];
    let mut v3 = combine_vecs(v1, v2);
    let firsts: Vec<i32> = (0..7).map(|_| v3.next().unwrap()).collect();
    println!("{firsts:?}");
    let singles = vec![-3, -2, 2, 3];
    let doubles = double_positives(&singles);
    assert_eq!(doubles.collect::<Vec<i32>>(), vec![4, 6]);
    let unit = Unit;
    let copied_unit = unit;
    println!("original: {:?} copy: {:?}", unit, copied_unit);
    let pair = Pair(Box::new(1), Box::new(2));
    let moved_pair = pair;
    let cloned_pair = moved_pair.clone();
    drop(moved_pair);
    println!("clone: {:?}", cloned_pair);
    println!("{}", comp_sci_student_greeting(&Grad));
    let form = Form { username: "rustacean".to_owned(), age: 28 };
    let username = <Form as UsernameWidget>::get(&form);
    let age = <Form as AgeWidget>::get(&form);
    println!("{username} {age}");
    let t = Celsius(21.456);
    println!("{} {} {}", t, t == 21.456, t != 0.0);
    let animals: Vec<Box<dyn Fn() -> String>> = vec![
        Box::new(|| Sheep::new("Shaun").noise().to_string()),
        Box::new(move || format!("{} is {}", form.username, form.age)),
    ];
    for a in &animals {
        println!("{}", a());
    }
    let evens = fibonacci().filter(|n| n % 2 == 0).take_while(|&n| n < 1000).collect::<Vec<_>>();
    let s = fibonacci().step_by(5).take(4).map(|n| n.to_string()).collect::<Vec<_>>().join("|");
    println!("{evens:?} {s}");
    let (small, big): (Vec<u32>, Vec<u32>) = fibonacci().take(12).partition(|&n| n < 20);
    println!("{small:?} {big:?} last={:?} nth={:?}", fibonacci().take(12).last(), fibonacci().nth(20));
}
