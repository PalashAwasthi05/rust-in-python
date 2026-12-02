use std::fmt::{self, Display, Formatter};

struct City {
    name: &'static str,
    lat: f32,
    lon: f32,
}

impl Display for City {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let lat_c = if self.lat >= 0.0 { 'N' } else { 'S' };
        let lon_c = if self.lon >= 0.0 { 'E' } else { 'W' };
        write!(f, "{}: {:.3}°{} {:.3}°{}", self.name, self.lat.abs(), lat_c, self.lon.abs(), lon_c)
    }
}

#[derive(Debug)]
struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

impl Display for Color {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "RGB ({}, {}, {}) 0x{:02X}{:02X}{:02X}", self.red, self.green, self.blue, self.red, self.green, self.blue)
    }
}

struct List(Vec<i32>);

impl Display for List {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let vec = &self.0;
        write!(f, "[")?;
        for (count, v) in vec.iter().enumerate() {
            if count != 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}: {}", count, v)?;
        }
        write!(f, "]")
    }
}

#[derive(Debug)]
struct Complex {
    real: f64,
    imag: f64,
}

impl Display for Complex {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if let Some(p) = f.precision() {
            write!(f, "{:.*} {} {:.*}i", p, self.real, if self.imag < 0.0 { '-' } else { '+' }, p, self.imag.abs())
        } else {
            write!(f, "{} {} {}i", self.real, if self.imag < 0.0 { '-' } else { '+' }, self.imag.abs())
        }
    }
}

struct Matrix(f32, f32, f32, f32);

impl Display for Matrix {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "( {} {} )", self.0, self.1)?;
        write!(f, "( {} {} )", self.2, self.3)
    }
}

struct Padded(&'static str);

impl Display for Padded {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.pad(self.0)
    }
}

#[derive(Debug, Default)]
struct Deep {
    name: String,
    tags: Vec<&'static str>,
    inner: Option<Box<Deep>>,
    pair: (i8, char),
}

#[allow(dead_code)]
#[derive(Debug)]
struct Unit;

#[allow(dead_code)]
#[derive(Debug)]
struct Tuple(i32, String);

fn main() {
    for city in [
        City { name: "Dublin", lat: 53.347778, lon: -6.259722 },
        City { name: "Oslo", lat: 59.95, lon: 10.75 },
        City { name: "Vancouver", lat: 49.25, lon: -123.1 },
    ] {
        println!("{city}");
    }
    for color in [
        Color { red: 128, green: 255, blue: 90 },
        Color { red: 0, green: 3, blue: 254 },
        Color { red: 0, green: 0, blue: 0 },
    ] {
        println!("{:?} -> {}", color, color);
    }
    println!("{}", List(vec![1, 2, 3]));
    println!("{}", List(vec![]));
    let c = Complex { real: 3.3, imag: -7.2 };
    println!("{} | {:.2} | {:?}", c, c, c);
    println!("{:#?}", c);
    let m = Matrix(1.1, 1.2, 2.1, 2.2);
    println!("Matrix:\n{}", m);
    println!("[{:>8}] [{:<8}] [{:^8}] [{:-^9}] [{:.2}]", Padded("ab"), Padded("cd"), Padded("ef"), Padded("gh"), Padded("truncate"));
    println!("{0}, this is {1}. {1}, this is {0}", "Alice", "Bob");
    println!("{subject} {verb} {object}", object = "the lazy dog", subject = "the quick brown fox", verb = "jumps over");
    println!("Base 10: {}  Base 2: {:b}  Base 8: {:o}  hex: {:x} {:X} {:#x} {:#b} {:#o}", 69420, 69420, 69420, 69420, 69420, 255, 5, 8);
    println!("{number:>5}|{number:<5}|{number:^5}|{number:05}|{number:+}", number = 1);
    println!("{:>width$}|{:0>w$}", 7, 42, width = 6, w = 4);
    let pi = 3.141592;
    println!("Pi is roughly {:.3} {pi:8.2} {pi:<8.1}| {pi:e}", pi);
    println!("{:?} {:?} {:?} {:?}", 1.0f64, 0.1f32 + 0.2f32, 1e21f64, 1.5e-7f64);
    println!("{} {} {} {}", f64::NAN, -f64::INFINITY, -0.0f64, 1e15);
    println!("{:?} {:?}", i64::MIN, u128::MAX);
    println!("{:?} {:?} {:?}", 'a', '\n', "tab\there \"quoted\" \u{7f} é");
    let d = Deep {
        name: "outer".into(),
        tags: vec!["x", "y"],
        inner: Some(Box::new(Deep { name: "inner".into(), ..Default::default() })),
        pair: (-1, 'q'),
    };
    println!("{:?}", d);
    println!("{:#?}", d);
    println!("{:?} {:?} {:#?}", Unit, Tuple(1, "t".into()), (1, "a"));
    println!("{:>10?}|{:<12?}|", Some(1), vec![1, 2]);
    println!("{:08.3} {:+08.2} {:>+9.1e}", -3.14159, 2.5, 12345.678);
    let s = format!("{:5}|{:<5}|{:^5}|{:>5}", true, 'x', "ü", 1.5);
    println!("{s}");
    eprintln!("this goes to stderr");
}
