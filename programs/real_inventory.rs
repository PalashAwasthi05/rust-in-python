use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, PartialEq)]
struct Item {
    sku: u32,
    name: String,
    category: &'static str,
    qty: u32,
    price_cents: u32,
}

fn item(sku: u32, name: &str, category: &'static str, qty: u32, price_cents: u32) -> Item {
    Item { sku, name: name.to_string(), category, qty, price_cents }
}

fn main() {
    let mut items = vec![
        item(1042, "widget", "hardware", 30, 199),
        item(1007, "gadget", "hardware", 0, 2499),
        item(2001, "manual", "books", 12, 1500),
        item(1500, "sprocket", "hardware", 30, 75),
        item(3003, "cable", "electronics", 120, 899),
        item(2002, "guide", "books", 3, 1500),
        item(3001, "adapter", "electronics", 45, 1299),
        item(1501, "sprocket-xl", "hardware", 7, 125),
        item(3002, "charger", "electronics", 0, 1999),
    ];

    items.sort_by(|a, b| a.category.cmp(b.category).then(b.qty.cmp(&a.qty)).then_with(|| a.name.cmp(&b.name)));
    println!("by category, qty desc, name:");
    for it in &items {
        println!("  {:<12} {:<12} {:>4} {:>7.2}", it.category, it.name, it.qty, it.price_cents as f64 / 100.0);
    }

    items.sort_unstable_by_key(|it| it.sku);
    let skus: Vec<u32> = items.iter().map(|it| it.sku).collect();
    println!("skus: {:?}", skus);
    for probe in [1500, 1501, 1600, 1000, 4000] {
        match items.binary_search_by_key(&probe, |it| it.sku) {
            Ok(i) => println!("sku {probe} found at {i}: {}", items[i].name),
            Err(i) => println!("sku {probe} missing, would insert at {i}"),
        }
    }
    println!("binary_search on skus: {:?} {:?}", skus.binary_search(&2002), skus.binary_search(&2500));

    let mut by_cat: HashMap<&str, Vec<&Item>> = HashMap::new();
    for it in &items {
        by_cat.entry(it.category).or_default().push(it);
    }
    let mut cats: Vec<_> = by_cat.keys().copied().collect();
    cats.sort();
    for c in &cats {
        let v = &by_cat[c];
        let value: u64 = v.iter().map(|it| it.qty as u64 * it.price_cents as u64).sum();
        println!("{c}: {} items, stock value {}", v.len(), value);
    }

    let mut price_index: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for it in &items {
        price_index.entry(it.price_cents).and_modify(|v| v.push(it.name.clone())).or_insert_with(|| vec![it.name.clone()]);
    }
    println!("price index: {:?}", price_index);
    let cheap: Vec<_> = price_index.range(..200).flat_map(|(_, v)| v.iter().cloned()).collect();
    println!("under 2.00: {:?}", cheap);
    if let Some((p, names)) = price_index.range(1000..).next() {
        println!("first >= 10.00: {p} {names:?}");
    }
    println!("max price entry: {:?}", price_index.last_key_value());

    let e = by_cat.entry("toys");
    println!("{:?}", e.key());
    let v = e.or_insert_with(Vec::new);
    println!("toys len {}", v.len());
    let removed = by_cat.remove("toys");
    println!("removed {:?}, contains books {}", removed, by_cat.contains_key("books"));
    let before = items.len();
    items.retain(|it| it.qty > 0);
    println!("retain removed {} out-of-stock", before - items.len());

    let mut restock: Vec<(u32, u32)> = vec![(1042, 5), (1042, 3), (1500, 10), (2001, 1), (2001, 4), (2001, 2), (3003, 9)];
    restock.dedup_by_key(|r| r.0);
    println!("deduped restock: {:?}", restock);
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for (sku, n) in &restock {
        *counts.entry(*sku).or_insert(0) += n;
    }
    for it in items.iter_mut() {
        if let Some(n) = counts.get(&it.sku) {
            it.qty += n;
        }
    }
    let mut names: Vec<String> = items.iter().map(|it| format!("{}x{}", it.name, it.qty)).collect();
    names.sort_by_key(|s| std::cmp::Reverse(s.len()));
    println!("{}", names.join(", "));

    let mut words = vec!["b", "a", "a", "c", "c", "c", "a"];
    words.dedup();
    println!("dedup: {:?}", words);
    let mut floats = vec![2.5, -1.0, 3.25, 0.0, -7.5];
    floats.sort_by(|a: &f64, b| b.partial_cmp(a).unwrap());
    println!("floats desc: {:?}", floats);
    let total_qty = items.iter().fold(0u32, |acc, it| acc + it.qty);
    let priciest = items.iter().max_by_key(|it| it.price_cents).map(|it| &it.name);
    println!("total qty {}, priciest {:?}", total_qty, priciest);
}
