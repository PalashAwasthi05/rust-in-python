use std::collections::HashMap;
use std::fmt::{self, Display};

trait Item: Display {
    fn name(&self) -> &str;
    fn unit_price(&self) -> f64;
    fn weight_kg(&self) -> f64 { 0.0 }
    fn category(&self) -> Category;
    fn taxable(&self) -> bool { true }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Category { Food, Tool, Book }

struct Grocery { name: String, price: f64, kg: f64 }
struct Tool { name: &'static str, price: f64, kg: f64, warranty_years: u8 }
struct Book { title: String, author: String, price: f64 }

impl Display for Grocery { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{} ({}kg)", self.name, self.kg) } }
impl Display for Tool { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{} [{}y warranty]", self.name, self.warranty_years) } }
impl Display for Book { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "\"{}\" by {}", self.title, self.author) } }

impl Item for Grocery {
    fn name(&self) -> &str { &self.name }
    fn unit_price(&self) -> f64 { self.price }
    fn weight_kg(&self) -> f64 { self.kg }
    fn category(&self) -> Category { Category::Food }
    fn taxable(&self) -> bool { false }
}
impl Item for Tool {
    fn name(&self) -> &str { self.name }
    fn unit_price(&self) -> f64 { self.price }
    fn weight_kg(&self) -> f64 { self.kg }
    fn category(&self) -> Category { Category::Tool }
}
impl Item for Book {
    fn name(&self) -> &str { &self.title }
    fn unit_price(&self) -> f64 { self.price }
    fn category(&self) -> Category { Category::Book }
}

struct Line { item: Box<dyn Item>, qty: u32 }

struct Cart { lines: Vec<Line>, coupons: Vec<Box<dyn Fn(&Cart, f64) -> f64>> }

impl Cart {
    fn subtotal(&self) -> f64 { self.lines.iter().map(|l| l.item.unit_price() * l.qty as f64).sum() }
    fn tax(&self, rate: f64) -> f64 { self.lines.iter().filter(|l| l.item.taxable()).map(|l| l.item.unit_price() * l.qty as f64 * rate).sum() }
    fn shipping(&self) -> f64 {
        let kg: f64 = self.lines.iter().map(|l| l.item.weight_kg() * l.qty as f64).sum();
        match kg { w if w == 0.0 => 0.0, w if w < 1.0 => 4.99, w => 4.99 + (w - 1.0).ceil() * 1.5 }
    }
    fn total(&self) -> f64 {
        let base = self.subtotal() + self.tax(0.0825) + self.shipping();
        self.coupons.iter().fold(base, |acc, c| c(self, acc))
    }
}

fn largest<'a>(items: &'a [Line]) -> Option<&'a dyn Item> {
    items.iter().max_by(|a, b| a.item.unit_price().total_cmp(&b.item.unit_price())).map(|l| l.item.as_ref())
}

fn describe(item: &impl Item) -> String { format!("{} @ {:.2}", item, item.unit_price()) }

fn main() {
    let hammer = Tool { name: "Hammer", price: 24.5, kg: 0.9, warranty_years: 2 };
    println!("{}", describe(&hammer));
    let mut cart = Cart { lines: vec![
        Line { item: Box::new(Grocery { name: "Apples".into(), price: 0.45, kg: 0.2 }), qty: 12 },
        Line { item: Box::new(hammer), qty: 1 },
        Line { item: Box::new(Book { title: "The Rust Book".into(), author: "Klabnik & Nichols".into(), price: 39.95 }), qty: 2 },
        Line { item: Box::new(Tool { name: "Saw", price: 31.0, kg: 1.4, warranty_years: 5 }), qty: 1 },
    ], coupons: vec![] };
    for l in &cart.lines {
        println!("{:>3} x {:<40} {:>8.2} {:?}", l.qty, l.item.to_string(), l.item.unit_price() * l.qty as f64, l.item.category());
    }
    println!("subtotal {:.2} tax {:.2} shipping {:.2} total {:.2}", cart.subtotal(), cart.tax(0.0825), cart.shipping(), cart.total());
    cart.coupons.push(Box::new(|_, t| if t > 100.0 { t - 10.0 } else { t }));
    let pct = 5.0;
    cart.coupons.push(Box::new(move |c, t| t * (1.0 - pct / 100.0) + if c.lines.len() > 3 { -1.0 } else { 0.0 }));
    println!("with coupons {:.2}", cart.total());
    let mut by_cat: HashMap<Category, (u32, f64)> = HashMap::new();
    for l in &cart.lines {
        let e = by_cat.entry(l.item.category()).or_insert((0, 0.0));
        e.0 += l.qty;
        e.1 += l.item.unit_price() * l.qty as f64;
    }
    let mut cats: Vec<_> = by_cat.into_iter().collect();
    cats.sort_by_key(|(c, _)| *c);
    for (c, (q, v)) in cats { println!("{:<6} qty={:<3} value={:>7.2}", format!("{c:?}"), q, v); }
    if let Some(top) = largest(&cart.lines) { println!("priciest: {} ({})", top.name(), top); }
    cart.lines.retain(|l| l.item.category() != Category::Tool);
    println!("after removing tools: {} lines, total {:.2}, shipping {:.2}", cart.lines.len(), cart.total(), cart.shipping());
    let names: Vec<&str> = cart.lines.iter().map(|l| l.item.name()).collect();
    println!("{names:?}");
    println!("{:.2} {:.2} {:.0} {:.1}", 2.675, 1.005, 2.5, 0.05);
}
