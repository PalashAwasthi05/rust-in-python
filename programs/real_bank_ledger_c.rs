use std::collections::BTreeMap;
use std::fmt;
use std::ops::{Add, AddAssign, Neg, Sub};

trait Currency: Copy + fmt::Debug {
    const CODE: &'static str;
    const SYMBOL: &'static str;
    const DECIMALS: u32;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Usd;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Jpy;

impl Currency for Usd { const CODE: &'static str = "USD"; const SYMBOL: &'static str = "$"; const DECIMALS: u32 = 2; }
impl Currency for Jpy { const CODE: &'static str = "JPY"; const SYMBOL: &'static str = "¥"; const DECIMALS: u32 = 0; }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Money<C: Currency> { minor: i64, currency: C }

impl<C: Currency> Money<C> {
    fn from_major(major: f64, currency: C) -> Self {
        Money { minor: (major * 10f64.powi(C::DECIMALS as i32)).round() as i64, currency }
    }
    fn as_major(&self) -> f64 { self.minor as f64 / 10f64.powi(C::DECIMALS as i32) }
}

impl<C: Currency> Add for Money<C> { type Output = Self; fn add(self, o: Self) -> Self { Money { minor: self.minor + o.minor, ..self } } }
impl<C: Currency> Sub for Money<C> { type Output = Self; fn sub(self, o: Self) -> Self { Money { minor: self.minor - o.minor, ..self } } }
impl<C: Currency> Neg for Money<C> { type Output = Self; fn neg(self) -> Self { Money { minor: -self.minor, ..self } } }
impl<C: Currency> AddAssign for Money<C> { fn add_assign(&mut self, o: Self) { self.minor += o.minor; } }

impl<C: Currency> fmt::Display for Money<C> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let sign = if self.minor < 0 { "-" } else if f.sign_plus() { "+" } else { "" };
        let abs = self.minor.unsigned_abs();
        let scale = 10u64.pow(C::DECIMALS);
        let whole = (abs / scale).to_string();
        let mut grouped = String::new();
        for (i, ch) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i) % 3 == 0 { grouped.push(','); }
            grouped.push(ch);
        }
        let text = if C::DECIMALS > 0 {
            format!("{}{}{}.{:0width$}", sign, C::SYMBOL, grouped, abs % scale, width = C::DECIMALS as usize)
        } else {
            format!("{}{}{}", sign, C::SYMBOL, grouped)
        };
        f.pad(&text)
    }
}

#[derive(Debug, Clone)]
struct Entry<C: Currency> { day: u32, memo: String, amount: Money<C> }

struct Ledger<C: Currency> { currency: C, entries: Vec<Entry<C>>, apr: f64 }

impl<C: Currency> Ledger<C> {
    fn post(&mut self, day: u32, memo: &str, major: f64) -> &mut Self {
        self.entries.push(Entry { day, memo: memo.to_owned(), amount: Money::from_major(major, self.currency) });
        self
    }
    fn balance_on(&self, day: u32) -> Money<C> {
        self.entries.iter().filter(|e| e.day <= day).fold(Money { minor: 0, currency: self.currency }, |acc, e| acc + e.amount)
    }
    fn statement(&self) {
        println!("== {} statement ==", C::CODE);
        let mut sorted = self.entries.clone();
        sorted.sort_by(|a, b| a.day.cmp(&b.day).then_with(|| b.amount.minor.cmp(&a.amount.minor)));
        let mut running = Money { minor: 0, currency: self.currency };
        for e in &sorted {
            running += e.amount;
            println!("{:>3} | {:<16.16} | {:>+14} | {:>14}", e.day, e.memo, e.amount, running);
        }
        let by_month: BTreeMap<u32, i64> = sorted.iter().fold(BTreeMap::new(), |mut m, e| {
            *m.entry((e.day - 1) / 30 + 1).or_insert(0) += e.amount.minor;
            m
        });
        for (month, minor) in by_month {
            println!("month {month}: net {:^14}|", Money { minor, currency: self.currency });
        }
    }
    fn project(&self, years: u32) {
        let mut bal = self.balance_on(u32::MAX).as_major();
        for y in 1..=years {
            let before = bal;
            for _ in 0..12 { bal *= 1.0 + self.apr / 12.0; }
            println!("year {y:>2}: {:>12.2} (+{:.3}%) {:e}", bal, (bal / before - 1.0) * 100.0, bal);
        }
    }
}

fn main() {
    let mut usd = Ledger { currency: Usd, entries: vec![], apr: 0.045 };
    usd.post(1, "opening deposit", 12500.0)
        .post(3, "rent", -1850.0)
        .post(3, "coffee beans and a very long memo", -18.99)
        .post(15, "salary", 4321.07)
        .post(31, "rent", -1850.0)
        .post(40, "refund", 0.01)
        .post(45, "car", -23999.995);
    usd.statement();
    println!("balance day 10: {}", usd.balance_on(10));
    println!("[{:<15}] [{:*^15}] [{}]", usd.balance_on(3), Money { minor: 1234567, currency: Usd }, -Money { minor: 5, currency: Usd });
    usd.project(3);

    let mut jpy = Ledger { currency: Jpy, entries: vec![], apr: 0.001 };
    jpy.post(2, "給料", 350000.0).post(5, "家賃", -98000.4).post(5, "ramen", -980.6);
    jpy.statement();
    let a = Money::from_major(1.005, Usd);
    let b = Money::from_major(2.675, Usd);
    println!("{} {} {:?} {}", a, b, a.max(b), (a - b).as_major());
    println!("{} {}", Usd::CODE, <Jpy as Currency>::SYMBOL);
}
