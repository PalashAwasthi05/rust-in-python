use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Status { Pending, Shipped, Delivered, Cancelled }

#[derive(Debug, Clone)]
struct Order { id: u32, customer: &'static str, total: u32, status: Status, items: Vec<(&'static str, u8)> }

fn o(id: u32, customer: &'static str, total: u32, status: Status, items: &[(&'static str, u8)]) -> Order {
    Order { id, customer, total, status, items: items.to_vec() }
}

fn main() {
    use Status::*;
    let mut orders = vec![
        o(17, "ann", 4200, Shipped, &[("pen", 3), ("ink", 1)]),
        o(3, "bob", 999, Pending, &[("pad", 1)]),
        o(42, "ann", 15000, Delivered, &[("desk", 1), ("lamp", 2)]),
        o(8, "cy", 4200, Cancelled, &[("pen", 10)]),
        o(23, "bob", 300, Delivered, &[("ink", 2)]),
        o(5, "dee", 7800, Shipped, &[("chair", 1), ("pen", 1)]),
        o(11, "cy", 650, Pending, &[]),
    ];
    orders.sort_unstable_by(|a, b| match b.total.cmp(&a.total) { Ordering::Equal => a.id.cmp(&b.id), ord => ord });
    println!("{:?}", orders.iter().map(|o| (o.id, o.total)).collect::<Vec<_>>());
    orders.sort_by_key(|o| (o.status, std::cmp::Reverse(o.total)));
    for o in &orders { println!("{:>3} {:<4} {:>6} {:?}", o.id, o.customer, o.total, o.status); }

    let mut by_id = orders.clone();
    by_id.sort_by_key(|o| o.id);
    let pos = by_id.binary_search_by(|o| o.id.cmp(&23));
    let idx = by_id.partition_point(|o| o.id < 10);
    println!("find 23 -> {:?}, first id>=10 at {} (id {})", pos, idx, by_id[idx].id);
    let (small, large) = by_id.split_at(idx);
    println!("small {} large {}", small.len(), large.len());

    let mut pens: HashMap<&str, u32> = HashMap::new();
    for o in orders.iter().filter(|o| o.status != Cancelled) {
        for (item, n) in &o.items {
            pens.entry(item).and_modify(|c| *c += *n as u32).or_insert(*n as u32);
        }
    }
    let mut pens: Vec<_> = pens.into_iter().collect();
    pens.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("item demand {:?}", pens);

    let mut per_customer: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    for o in &orders {
        let e = per_customer.entry(o.customer).or_insert((0, 0));
        e.0 += 1;
        e.1 += o.total;
    }
    for (c, (n, sum)) in &per_customer { println!("{c}: {n} orders, avg {:.1}", *sum as f64 / *n as f64); }
    let top = per_customer.iter().max_by(|a, b| a.1 .1.cmp(&b.1 .1)).map(|(c, _)| *c);
    println!("top customer {:?}", top);

    let mut statuses: Vec<Status> = orders.iter().map(|o| o.status).collect();
    statuses.sort();
    statuses.dedup();
    println!("statuses {:?}", statuses);
    let mut totals: Vec<u32> = orders.iter().map(|o| o.total).collect();
    totals.sort_unstable();
    totals.dedup_by(|a, b| *a / 1000 == *b / 1000);
    println!("dedup by thousands {:?}", totals);
    let mut ids: Vec<u32> = orders.iter().map(|o| o.id).collect();
    ids.sort();
    ids.retain_mut(|id| { *id *= 10; *id % 20 != 0 });
    println!("retain_mut {:?}", ids);
    let groups: Vec<Vec<u32>> = {
        let mut sorted: Vec<u32> = orders.iter().map(|o| o.total).collect();
        sorted.sort();
        sorted.chunk_by(|a, b| b - a < 1000).map(|g| g.to_vec()).collect()
    };
    println!("chunk_by {:?}", groups);
    let customers: BTreeSet<&str> = orders.iter().map(|o| o.customer).collect();
    let shipped: BTreeSet<&str> = orders.iter().filter(|o| o.status == Shipped).map(|o| o.customer).collect();
    println!("never shipped: {:?}", customers.difference(&shipped).collect::<Vec<_>>());
    println!("range ids 5..=17: {:?}", by_id.iter().filter(|o| (5..=17).contains(&o.id)).map(|o| o.id).collect::<Vec<_>>());
    let mut tree: BTreeMap<u32, &str> = orders.iter().map(|o| (o.id, o.customer)).collect();
    let split = tree.split_off(&17);
    println!("{:?} | {:?}", tree, split);
    println!("{:?} {:?}", tree.first_key_value(), split.range(20..).next_back());
    if let Some(v) = tree.get_mut(&3) { *v = "robert"; }
    tree.retain(|k, _| k % 2 == 1);
    println!("{:?} pop_first={:?}", tree, tree.clone().pop_first());
    let mut rotated = [1, 2, 3, 4, 5];
    rotated.rotate_left(2);
    let mut sw = rotated;
    sw.swap(0, 4);
    println!("{:?} {:?} {:?}", rotated, sw, rotated.iter().rev().skip(1).step_by(2).collect::<Vec<_>>());
    println!("contains {} starts {} concat {:?}", rotated.contains(&4), rotated.starts_with(&[3, 4]), [[1, 2], [3, 4]].concat());
    let mut v = vec![5, 1, 4];
    v.extend_from_slice(&[9, 0]);
    v.insert(1, 7);
    let drained: Vec<_> = v.drain(1..3).collect();
    v.truncate(3);
    println!("{:?} drained {:?} first {:?} last {:?} split_last {:?}", v, drained, v.first(), v.last(), v.split_last());
}
