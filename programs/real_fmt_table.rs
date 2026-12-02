use std::fmt::{self, Alignment, Display, Formatter, Write};

struct Celsius(f64);
impl Display for Celsius {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let prec = f.precision().unwrap_or(1);
        let s = format!("{:.*}°C", prec, self.0);
        match f.width() {
            Some(w) => match f.align() {
                Some(Alignment::Left) => write!(f, "{:<w$}", s, w = w),
                Some(Alignment::Center) => write!(f, "{:^w$}", s, w = w),
                _ => write!(f, "{:>w$}", s, w = w),
            },
            None => f.write_str(&s),
        }
    }
}

struct Name<'a>(&'a str);
impl Display for Name<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { f.pad(self.0) }
}

struct Id(i64);
impl Display for Id {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result { f.pad_integral(self.0 >= 0, "#", &self.0.unsigned_abs().to_string()) }
}
impl fmt::LowerHex for Id {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result { fmt::LowerHex::fmt(&self.0, f) }
}
impl fmt::Binary for Id {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result { write!(f, "b{:b}", self.0) }
}

struct Flags;
impl Display for Flags {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "plus={} minus={} alt={} zero={} fill={:?} w={:?} p={:?}", f.sign_plus(), f.sign_minus(), f.alternate(),
               f.sign_aware_zero_pad(), f.fill(), f.width(), f.precision())
    }
}

#[derive(Debug)]
struct Row { city: &'static str, temp: f64, delta: i32, ratio: f64 }

fn table(rows: &[Row]) -> Result<String, fmt::Error> {
    let w = rows.iter().map(|r| r.city.chars().count()).max().unwrap_or(4).max(4);
    let mut out = String::new();
    writeln!(out, "+{:-<w$}+{:-^10}+{:->7}+{:-^9}+", "", "", "", "", w = w + 2)?;
    writeln!(out, "| {:<w$} |{:^10}|{:>7}|{:^9}|", "City", "Temp", "Δ", "Ratio", w = w)?;
    writeln!(out, "+{}+", ["-".repeat(w + 2), "-".repeat(10), "-".repeat(7), "-".repeat(9)].join("+"))?;
    for r in rows {
        writeln!(out, "| {:<w$} |{:>10.2}|{:>+7}|{:^9.3e}|", Name(r.city), Celsius(r.temp), r.delta, r.ratio, w = w)?;
    }
    write!(out, "{} rows", rows.len())?;
    Ok(out)
}

fn main() {
    let rows = [
        Row { city: "Zürich", temp: 3.456, delta: -2, ratio: 0.00123 },
        Row { city: "São Paulo", temp: 28.0, delta: 5, ratio: 1234.5 },
        Row { city: "Oslo", temp: -11.95, delta: 0, ratio: 1.0 },
    ];
    println!("{}", table(&rows).unwrap());
    println!("[{}] [{:8}] [{:<8.0}] [{:^9.3}]", Celsius(21.5), Celsius(21.5), Celsius(-0.4), Celsius(100.0));
    println!("[{}] [{:>8}] [{:-^9}] [{:.2}] [{:>5.1}]", Name("abc"), Name("abc"), Name("mid"), Name("truncate"), Name("xyz"));
    println!("[{}] [{:+}] [{:>8}] [{:<8}] [{:08}] [{:+08}]", Id(42), Id(42), Id(-7), Id(5), Id(-31), Id(9));
    println!("[{:x}] [{:#x}] [{:08x}] [{:b}] [{:#b}]", Id(255), Id(255), Id(-1), Id(5), Id(5));
    println!("{}", Flags);
    println!("{:+#012.3}", Flags);
    println!("{:*<-7}", Flags);
    println!("{:>1$}|{2:^0$}|", 5, 7, "x");
    let mut s = String::new();
    for (i, w) in ["a", "bb", "ccc"].iter().enumerate() {
        write!(&mut s, "{:>width$}{}", w, if i < 2 { "," } else { "\n" }, width = i * 2 + 1).unwrap();
    }
    print!("{s}");
    let items = vec![("apples", 3, 0.5), ("kiwis", 12, 0.25), ("melon", 1, 3.0)];
    let total: f64 = items.iter().map(|(_, n, p)| *n as f64 * p).sum();
    for (name, n, p) in &items {
        println!("{name:.<12}{n:>4} x {p:>5.2} = {:>6.2}", *n as f64 * p);
    }
    println!("{:=>30}", "");
    println!("{:<12}{:>18.2}", "TOTAL", total);
    println!("{}", format!("{:?}", format!("{:>4}|{:<4}|", 1, 2)));
    let v = 1234567.891f64;
    println!("{v:e} {v:E} {v:.3e} {:e} {:e}", 0.0, -1e-300);
    println!("{:?} {:?} {:?}", 1e-300 * 1e-300, f64::MAX * 2.0, (-1.0f64).sqrt());
    println!("{} {} {}", 1.0e7, 1.2345e-5f32, f32::MAX);
    println!("{:.3} {:.3} {:10.3e}|", f32::MIN_POSITIVE, 2.0f32.powf(0.5), 299792458.0f32);
}
