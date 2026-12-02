use std::collections::BTreeMap;
use std::io::{self, BufRead, BufWriter, Cursor, Write};

#[derive(Debug, Clone)]
struct Sale {
    region: String,
    product: String,
    units: u32,
    price_cents: u64,
}

fn split_csv_line(line: &str) -> Vec<String> {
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
            (c, _) => cur.push(c),
        }
    }
    fields.push(cur);
    fields
}

fn parse_price(s: &str) -> Result<u64, String> {
    let s = s.trim().trim_start_matches('$');
    let (whole, frac) = s.split_once('.').unwrap_or((s, "0"));
    let whole: u64 = whole.parse().map_err(|e| format!("price {s:?}: {e}"))?;
    let frac = format!("{:0<2}", frac);
    let cents: u64 = frac[..2].parse().map_err(|e| format!("cents {frac:?}: {e}"))?;
    Ok(whole * 100 + cents)
}

fn load<R: BufRead>(reader: R) -> (Vec<Sale>, Vec<String>) {
    let mut sales = Vec::new();
    let mut errors = Vec::new();
    for (n, line) in reader.lines().enumerate().skip(1) {
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                errors.push(format!("line {}: {e}", n + 1));
                continue;
            }
        };
        if line.trim().is_empty() {
            continue;
        }
        let f = split_csv_line(&line);
        if f.len() != 4 {
            errors.push(format!("line {}: expected 4 fields, got {}", n + 1, f.len()));
            continue;
        }
        let units = match f[2].trim().parse::<u32>() {
            Ok(u) => u,
            Err(e) => {
                errors.push(format!("line {}: units {:?}: {}", n + 1, f[2], e));
                continue;
            }
        };
        match parse_price(&f[3]) {
            Ok(price_cents) => sales.push(Sale { region: f[0].trim().to_string(), product: f[1].clone(), units, price_cents }),
            Err(e) => errors.push(format!("line {}: {e}", n + 1)),
        }
    }
    (sales, errors)
}

fn money(cents: u64) -> String {
    let dollars = (cents / 100).to_string();
    let mut grouped = String::new();
    for (i, ch) in dollars.chars().enumerate() {
        if i > 0 && (dollars.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    format!("${}.{:02}", grouped, cents % 100)
}

fn write_report<W: Write>(out: &mut W, sales: &[Sale]) -> io::Result<()> {
    let mut by_region: BTreeMap<&str, BTreeMap<&str, (u32, u64)>> = BTreeMap::new();
    for s in sales {
        let entry = by_region.entry(&s.region).or_default().entry(&s.product).or_insert((0, 0));
        entry.0 += s.units;
        entry.1 += s.units as u64 * s.price_cents;
    }
    writeln!(out, "{:<8} {:<22} {:>6} {:>14}", "REGION", "PRODUCT", "UNITS", "REVENUE")?;
    writeln!(out, "{}", "=".repeat(53))?;
    let mut grand = 0;
    for (region, products) in &by_region {
        let mut subtotal = 0;
        for (product, (units, revenue)) in products {
            writeln!(out, "{:<8} {:<22} {:>6} {:>14}", region, product, units, money(*revenue))?;
            subtotal += revenue;
        }
        writeln!(out, "{:<8} {:<22} {:>6} {:>14}", "", "subtotal", "", money(subtotal))?;
        grand += subtotal;
    }
    writeln!(out, "{}", "-".repeat(53))?;
    writeln!(out, "{:<31} {:>21}", "TOTAL", money(grand))?;
    let best = sales.iter().max_by_key(|s| (s.units as u64 * s.price_cents, std::cmp::Reverse(s.product.clone())));
    if let Some(b) = best {
        writeln!(out, "best single line: {} / {} ({})", b.region, b.product, money(b.units as u64 * b.price_cents))?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    let data = "region,product,units,price
north,Widget,10,$2.50
south,\"Gadget, deluxe\",3,19.99
north,Gizmo,7,5
east,Widget,abc,2.50
south,Widget,4,2.5
west,\"Quote \"\"Q\"\" Thing\",1,1234567.89
north,Widget,5,2.50
bad line without fields

east,Gizmo,2,5.x
east,Gizmo,12,4.75
";
    let (sales, errors) = load(Cursor::new(data));
    println!("parsed {} sales, {} errors", sales.len(), errors.len());
    for e in &errors {
        println!("  ! {e}");
    }
    let stdout = io::stdout();
    let mut w = BufWriter::new(stdout.lock());
    write_report(&mut w, &sales)?;
    drop(w);
    let mut buf: Vec<u8> = Vec::new();
    write_report(&mut buf, &sales[..2])?;
    let text = String::from_utf8(buf).expect("utf8");
    println!("second report has {} lines, {} bytes; last: {:?}", text.lines().count(), text.len(), text.lines().last());
    println!("{:?}", split_csv_line(r#"a,"b,c",,"d""e""#));
    println!("{} {} {}", money(0), money(100_000_000), money(99));
    Ok(())
}
