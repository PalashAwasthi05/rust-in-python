use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};

#[derive(Debug)]
enum Tree {
    Leaf { freq: usize, ch: char },
    Node { freq: usize, left: Box<Tree>, right: Box<Tree> },
}

impl Tree {
    fn freq(&self) -> usize {
        match self { Tree::Leaf { freq, .. } | Tree::Node { freq, .. } => *freq }
    }
    fn min_char(&self) -> char {
        match self { Tree::Leaf { ch, .. } => *ch, Tree::Node { left, right, .. } => left.min_char().min(right.min_char()) }
    }
}

struct Entry(Box<Tree>);

impl PartialEq for Entry { fn eq(&self, o: &Self) -> bool { self.cmp(o) == Ordering::Equal } }
impl Eq for Entry {}
impl PartialOrd for Entry { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for Entry {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.freq().cmp(&self.0.freq()).then_with(|| o.0.min_char().cmp(&self.0.min_char()))
    }
}

fn build(text: &str) -> Option<Box<Tree>> {
    let mut freq: BTreeMap<char, usize> = BTreeMap::new();
    text.chars().for_each(|c| *freq.entry(c).or_insert(0) += 1);
    let mut heap: BinaryHeap<Entry> = freq.into_iter().map(|(ch, freq)| Entry(Box::new(Tree::Leaf { freq, ch }))).collect();
    while heap.len() > 1 {
        let a = heap.pop()?.0;
        let b = heap.pop()?.0;
        heap.push(Entry(Box::new(Tree::Node { freq: a.freq() + b.freq(), left: a, right: b })));
    }
    heap.pop().map(|e| e.0)
}

fn codes(t: &Tree, prefix: String, out: &mut BTreeMap<char, String>) {
    match t {
        Tree::Leaf { ch, .. } => { out.insert(*ch, if prefix.is_empty() { "0".to_string() } else { prefix }); }
        Tree::Node { left, right, .. } => {
            codes(left, format!("{prefix}0"), out);
            codes(right, prefix + "1", out);
        }
    }
}

fn pack(bits: &str) -> (Vec<u8>, usize) {
    let bytes = bits.as_bytes().chunks(8).map(|chunk| {
        chunk.iter().enumerate().fold(0u8, |acc, (i, &b)| acc | (((b - b'0') as u8) << (7 - i)))
    }).collect();
    (bytes, bits.len())
}

fn decode(tree: &Tree, bytes: &[u8], nbits: usize) -> String {
    let mut out = String::new();
    let mut node = tree;
    for i in 0..nbits {
        let bit = (bytes[i / 8] >> (7 - i % 8)) & 1;
        if let Tree::Node { left, right, .. } = node {
            node = if bit == 0 { left } else { right };
        }
        if let Tree::Leaf { ch, .. } = node {
            out.push(*ch);
            node = tree;
        }
    }
    if let Tree::Leaf { ch, .. } = tree { return std::iter::repeat(*ch).take(nbits).collect(); }
    out
}

fn main() {
    for text in ["abracadabra", "the quick brown fox jumps over the lazy dog", "aaaa", "héllo wörld ✓✓"] {
        let tree = build(text).unwrap();
        let mut table = BTreeMap::new();
        codes(&tree, String::new(), &mut table);
        let encoded: String = text.chars().map(|c| table[&c].as_str()).collect();
        let (bytes, nbits) = pack(&encoded);
        let back = decode(&tree, &bytes, nbits);
        println!("{:?}", text);
        let widths: Vec<String> = table.iter().map(|(c, code)| format!("{c:?}={code}")).collect();
        println!("  codes: {}", widths.join(" "));
        println!("  bits={} bytes={:02x?} ratio={:.3}", nbits, &bytes[..bytes.len().min(6)], nbits as f64 / (text.len() * 8) as f64);
        println!("  roundtrip ok: {} root freq {}", back == text, tree.freq());
        let avg: f64 = table.iter().map(|(c, code)| code.len() * text.matches(*c).count()).sum::<usize>() as f64 / text.chars().count() as f64;
        println!("  avg code len {:.4}", avg);
    }
    println!("{:?}", build("").map(|t| t.freq()));
    if let Some(t) = build("ab") { println!("{:?}", t); }
}
