#[derive(Debug, Clone, PartialEq)]
struct Item {
    sku: u32,
    name: &'static str,
    qty: i32,
    price: f64,
}

fn restock_plan(items: &[Item], threshold: i32) -> Vec<(u32, i32)> {
    items.iter().filter(|i| i.qty < threshold).map(|i| (i.sku, threshold * 2 - i.qty)).collect()
}

fn main() {
    let mut items = vec![
        Item { sku: 1042, name: "bolt", qty: 120, price: 0.12 },
        Item { sku: 1001, name: "nut", qty: 8, price: 0.05 },
        Item { sku: 2310, name: "washer", qty: 0, price: 0.02 },
        Item { sku: 1500, name: "bracket", qty: 15, price: 2.75 },
        Item { sku: 1499, name: "hinge", qty: 15, price: 4.10 },
        Item { sku: 3001, name: "gasket", qty: 3, price: 1.30 },
        Item { sku: 1001, name: "nut", qty: 8, price: 0.05 },
    ];
    items.sort_by_key(|i| i.sku);
    items.dedup();
    println!("{} unique skus: {:?}", items.len(), items.iter().map(|i| i.sku).collect::<Vec<_>>());
    match items.binary_search_by_key(&1500, |i| i.sku) {
        Ok(idx) => println!("found 1500 at {idx}: {}", items[idx].name),
        Err(idx) => println!("1500 would go at {idx}"),
    }
    println!("{:?}", items.binary_search_by(|i| i.sku.cmp(&2000)));
    let value: f64 = items.iter().map(|i| i.qty as f64 * i.price).sum();
    println!("inventory value {:.2}", value);
    println!("restock {:?}", restock_plan(&items, 10));
    let (low, ok): (Vec<&Item>, Vec<&Item>) = items.iter().partition(|i| i.qty < 10);
    println!("low {:?} ok {:?}", low.iter().map(|i| i.name).collect::<Vec<_>>(), ok.len());
    items.sort_by(|a, b| b.price.partial_cmp(&a.price).unwrap().then_with(|| a.name.cmp(b.name)));
    println!("by price desc: {:?}", items.iter().map(|i| i.name).collect::<Vec<_>>());
    items.sort_by_cached_key(|i| i.name.len());
    println!("by name len: {:?}", items.iter().map(|i| i.name).collect::<Vec<_>>());
    let pos = items.iter().position(|i| i.qty == 0).unwrap();
    let removed = items.remove(pos);
    println!("removed {removed:?}");
    items.retain(|i| i.price < 4.0);
    items.truncate(4);
    for w in items.windows(2) {
        println!("{} -> {} ({:+})", w[0].name, w[1].name, w[1].qty - w[0].qty);
    }
    let qtys: Vec<i32> = items.iter().map(|i| i.qty).collect();
    for chunk in qtys.chunks(3) {
        print!("{:?} ", chunk);
    }
    println!();
    let mut nums: Vec<i32> = (1..=12).collect();
    nums.rotate_right(3);
    println!("{:?}", nums);
    nums.reverse();
    nums.swap(0, 11);
    println!("{:?} first {:?} last {:?}", nums, nums.first(), nums.last());
    let (left, right) = nums.split_at_mut(6);
    left[0] += right[0];
    println!("{:?} | {:?}", left, right);
    let mut drained: Vec<i32> = nums.drain(2..5).collect();
    drained.extend_from_slice(&[100, 200]);
    println!("drained {:?} remaining {:?}", drained, nums);
    nums.insert(1, -1);
    nums.splice(0..2, [7, 7, 7]);
    println!("{:?} contains 7? {} starts {:?}", nums, nums.contains(&7), nums.starts_with(&[7, 7]));
    nums.dedup_by_key(|x| *x / 10);
    println!("{:?}", nums);
    let sum_sq: i64 = nums.iter().map(|&x| (x as i64).pow(2)).sum();
    let max = nums.iter().max().copied();
    let min_pos = nums.iter().enumerate().min_by_key(|&(_, v)| v).map(|(i, _)| i);
    println!("{sum_sq} {max:?} {min_pos:?}");
    let concat = [vec![1, 2], vec![3], vec![]].concat();
    let joined = [["a", "b"].join("+"), ["c"].join("+")].join(" | ");
    println!("{concat:?} {joined}");
    let mut grid = vec![vec!['.'; 5]; 3];
    grid[1][2] = '#';
    grid[2].fill('~');
    for row in &grid {
        println!("{}", row.iter().collect::<String>());
    }
    let flat: Vec<char> = grid.into_iter().flatten().filter(|c| *c != '.').collect();
    println!("{flat:?}");
    let arr = [5, 3, 8, 1];
    let mut sorted = arr;
    sorted.sort_unstable();
    println!("{:?} {:?} {}", arr, sorted, arr.iter().rev().skip(1).step_by(2).map(|x| x.to_string()).collect::<Vec<_>>().join(","));
    println!("{:?}", sorted.iter().rposition(|&x| x < 5));
    println!("{:?}", [1.5f64, -0.0, 2.25].iter().cloned().fold(f64::NAN, f64::min));
    let mut floats = vec![2.5, -1.0, 9.75, 0.0];
    floats.sort_by(f64::total_cmp);
    println!("{:?}", floats);
}
