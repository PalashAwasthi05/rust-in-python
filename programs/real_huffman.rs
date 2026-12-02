use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Tree { Leaf(char), Node(Box<Tree>, Box<Tree>) }

fn build(text: &str) -> Option<Tree> {
    let mut freq: BTreeMap<char, usize> = BTreeMap::new();
    for c in text.chars() { *freq.entry(c).or_insert(0) += 1; }
    let mut heap: BinaryHeap<Reverse<(usize, usize, Tree)>> = BinaryHeap::new();
    let mut id = 0;
    for (c, n) in freq { heap.push(Reverse((n, id, Tree::Leaf(c)))); id += 1; }
    while heap.len() > 1 {
        let Reverse((n1, _, a)) = heap.pop()?;
        let Reverse((n2, _, b)) = heap.pop()?;
        heap.push(Reverse((n1 + n2, id, Tree::Node(Box::new(a), Box::new(b)))));
        id += 1;
    }
    heap.pop().map(|Reverse((_, _, t))| t)
}

fn codes(t: &Tree, prefix: String, out: &mut HashMap<char, String>) {
    match t {
        Tree::Leaf(c) => { out.insert(*c, if prefix.is_empty() { "0".into() } else { prefix }); }
        Tree::Node(l, r) => {
            codes(l, prefix.clone() + "0", out);
            codes(r, prefix + "1", out);
        }
    }
}

fn encode(text: &str, table: &HashMap<char, String>) -> Vec<u8> {
    let bits: String = text.chars().map(|c| table[&c].as_str()).collect();
    bits.as_bytes().chunks(8).map(|chunk| {
        chunk.iter().enumerate().fold(0u8, |acc, (i, &b)| acc | ((b - b'0') << (7 - i)))
    }).collect()
}

fn decode(bytes: &[u8], nbits: usize, tree: &Tree) -> String {
    let mut out = String::new();
    let mut node = tree;
    for i in 0..nbits {
        let bit = (bytes[i / 8] >> (7 - i % 8)) & 1;
        if let Tree::Node(l, r) = node { node = if bit == 0 { l } else { r }; }
        if let Tree::Leaf(c) = node { out.push(*c); node = tree; }
    }
    out
}

fn main() {
    for text in ["abracadabra", "the rain in spain stays mainly in the plain", "aaaa", "héllo wörld ✓✓✓"] {
        let tree = build(text).unwrap();
        let mut table = HashMap::new();
        codes(&tree, String::new(), &mut table);
        let mut sorted: Vec<(&char, &String)> = table.iter().collect();
        sorted.sort_by_key(|&(c, code)| (code.len(), *c));
        let nbits: usize = text.chars().map(|c| table[&c].len()).sum();
        let packed = encode(text, &table);
        let back = decode(&packed, nbits, &tree);
        println!("{text:?}: {} bits vs {} raw, ratio {:.3}, ok={}", nbits, text.len() * 8, nbits as f64 / (text.len() * 8) as f64, back == text);
        for (c, code) in sorted.iter().take(5) { println!("   {:?} => {}", c, code); }
        println!("   bytes {:02x?}", &packed[..packed.len().min(6)]);
    }
    println!("{:?}", build(""));
    println!("{:?}", build("ab"));
    let t1 = Tree::Leaf('a');
    let t2 = Tree::Node(Box::new(Tree::Leaf('a')), Box::new(Tree::Leaf('b')));
    println!("{:?} {}", t1.cmp(&t2), t1 < t2);
    let mut h = BinaryHeap::from([Reverse(3), Reverse(1), Reverse(2)]);
    h.extend([Reverse(0)]);
    println!("{:?}", h.into_sorted_vec());
}
