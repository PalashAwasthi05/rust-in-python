use std::collections::BTreeMap;
use std::fmt;

const DATA: &str = r#"region,product,units,price,note
North,"Widget, Large",10,2.50,ok
South,Gadget,3,10.00,"said ""hi"""
North,Gadget,7,9.75,
East,"Widget, Large",1,2.50,refund?
South,Widget,12,1.25,ok
East,Doohickey,4,99.99,"multi, comma"
North,Widget,0,1.25,none sold
West,Gadget,x,9.75,bad units
"#;

#[derive(Debug)]
enum ParseError {
    BadNumber { line: usize, field: &'static str, value: String },
    WrongArity { line: usize, got: usize },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::BadNumber { line, field, value } => write!(f, "line {line}: bad {field} {value:?}"),
            ParseError::WrongArity { line, got } => write!(f, "line {}: expected 5 fields, got {}", line, got),
        }
    }
}

fn split_csv(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, in_quotes) {
            ('"', true) if chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            ('"', _) => in_quotes = !in_quotes,
            (',', false) => fields.push(std::mem::take(&mut cur)),
            (other, _) => cur.push(other),
        }
    }
    fields.push(cur);
    fields
}

#[derive(Debug, Clone)]
struct Sale {
    region: String,
    product: String,
    units: u32,
    price: f64,
}

fn parse(line_no: usize, line: &str) -> Result<Sale, ParseError> {
    let f = split_csv(line);
    if f.len() != 5 {
        return Err(ParseError::WrongArity { line: line_no, got: f.len() });
    }
    let units = f[2].parse::<u32>().map_err(|_| ParseError::BadNumber { line: line_no, field: "units", value: f[2].clone() })?;
    let price: f64 = f[3].parse().map_err(|_| ParseError::BadNumber { line: line_no, field: "price", value: f[3].clone() })?;
    Ok(Sale { region: f[0].clone(), product: f[1].clone(), units, price })
}

#[derive(Default, Debug)]
struct Agg {
    count: usize,
    units: u32,
    revenue: f64,
}

fn main() {
    let mut lines = DATA.lines().enumerate();
    let (_, header) = lines.next().unwrap();
    let cols = split_csv(header);
    println!("columns: {:?}", cols);
    let mut sales = Vec::new();
    let mut errors = Vec::new();
    for (i, line) in lines {
        let fields = split_csv(line);
        println!("{:>2}: {:?}", i + 1, fields);
        match parse(i + 1, line) {
            Ok(s) => sales.push(s),
            Err(e) => errors.push(e),
        }
    }
    for e in &errors {
        println!("error: {e}");
        println!("debug: {e:?}");
    }

    let mut by_region: BTreeMap<&str, Agg> = BTreeMap::new();
    for s in &sales {
        let a = by_region.entry(&s.region).or_default();
        a.count += 1;
        a.units += s.units;
        a.revenue += s.units as f64 * s.price;
    }
    println!("{:<8}|{:>5}|{:>6}|{:>10}|{:>8}", "region", "n", "units", "revenue", "avg");
    println!("{}", "-".repeat(41));
    for (region, a) in &by_region {
        let avg = if a.units == 0 { 0.0 } else { a.revenue / a.units as f64 };
        println!("{:<8}|{:>5}|{:>6}|{:>10.2}|{:>8.2}", region, a.count, a.units, a.revenue, avg);
    }
    let total: f64 = by_region.values().map(|a| a.revenue).sum();
    println!("{:<8}|{:>24.2}", "total", total);

    let mut by_product: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for s in sales.iter().filter(|s| s.units > 0) {
        by_product.entry(s.product.to_uppercase()).or_insert_with(Vec::new).push(s.price);
    }
    for (p, prices) in by_product.iter() {
        let mean = prices.iter().sum::<f64>() / prices.len() as f64;
        let max = prices.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        println!("{p:15} mean={mean:.2} max={max:.3} n={}", prices.len());
    }
    let best = sales.iter().max_by(|a, b| (a.units as f64 * a.price).partial_cmp(&(b.units as f64 * b.price)).unwrap()).unwrap();
    println!("best sale: {:?}", best);
}
