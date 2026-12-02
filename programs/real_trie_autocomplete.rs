use std::collections::BTreeMap;

#[derive(Default, Debug)]
struct TrieNode { children: BTreeMap<char, TrieNode>, terminal: bool, weight: u32 }

#[derive(Default)]
struct Trie { root: TrieNode, words: usize }

impl Trie {
    fn insert(&mut self, word: &str, weight: u32) {
        let mut node = &mut self.root;
        for c in word.chars() { node = node.children.entry(c).or_default(); }
        if !node.terminal { self.words += 1; }
        node.terminal = true;
        node.weight += weight;
    }
    fn find(&self, prefix: &str) -> Option<&TrieNode> {
        prefix.chars().try_fold(&self.root, |n, c| n.children.get(&c))
    }
    fn contains(&self, word: &str) -> bool { self.find(word).is_some_and(|n| n.terminal) }
    fn collect(node: &TrieNode, prefix: &mut String, out: &mut Vec<(String, u32)>) {
        if node.terminal { out.push((prefix.clone(), node.weight)); }
        for (&c, child) in &node.children {
            prefix.push(c);
            Self::collect(child, prefix, out);
            prefix.pop();
        }
    }
    fn complete(&self, prefix: &str, k: usize) -> Vec<(String, u32)> {
        let Some(node) = self.find(prefix) else { return Vec::new() };
        let mut out = Vec::new();
        let mut buf = prefix.to_string();
        Self::collect(node, &mut buf, &mut out);
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out.truncate(k);
        out
    }
    fn remove(&mut self, word: &str) -> bool {
        fn go(node: &mut TrieNode, chars: &[char]) -> (bool, bool) {
            match chars.split_first() {
                None => {
                    if !node.terminal { return (false, false); }
                    node.terminal = false;
                    node.weight = 0;
                    (true, node.children.is_empty())
                }
                Some((c, rest)) => {
                    let Some(child) = node.children.get_mut(c) else { return (false, false) };
                    let (removed, prune) = go(child, rest);
                    if prune { node.children.remove(c); }
                    (removed, removed && node.children.is_empty() && !node.terminal)
                }
            }
        }
        let chars: Vec<char> = word.chars().collect();
        let (removed, _) = go(&mut self.root, &chars);
        if removed { self.words -= 1; }
        removed
    }
    fn node_count(&self) -> usize {
        fn count(n: &TrieNode) -> usize { 1 + n.children.values().map(count).sum::<usize>() }
        count(&self.root)
    }
    fn longest_common_prefix(&self) -> String {
        let mut out = String::new();
        let mut node = &self.root;
        while node.children.len() == 1 && !node.terminal {
            let (c, next) = node.children.iter().next().unwrap();
            out.push(*c);
            node = next;
        }
        out
    }
}

fn main() {
    let corpus = "car card care careful cart carbon cat catalog dog dot dote car care car cart card card zebra zéro zèbre";
    let mut t = Trie::default();
    for w in corpus.split_whitespace() { t.insert(w, 1); }
    t.insert("carpet", 5);
    println!("words {} nodes {}", t.words, t.node_count());
    for p in ["car", "ca", "do", "z", "zé", "x", ""] {
        let got = t.complete(p, 4);
        let shown: Vec<String> = got.iter().map(|(w, n)| format!("{w}({n})")).collect();
        println!("{:>4} -> {}", format!("{p:?}"), shown.join(" "));
    }
    for w in ["car", "ca", "cards", "zèbre"] { println!("contains {w:?}: {}", t.contains(w)); }
    println!("remove car: {} contains car: {} cart still: {}", t.remove("car"), t.contains("car"), t.contains("cart"));
    println!("remove careful: {} nodes {}", t.remove("careful"), t.node_count());
    println!("remove nope: {}", t.remove("nope"));
    let mut lcp = Trie::default();
    for w in ["interview", "internet", "interval", "internal"] { lcp.insert(w, 1); }
    println!("lcp {:?}", lcp.longest_common_prefix());
    let first = t.find("do").map(|n| n.children.keys().collect::<String>());
    println!("{:?}", first);
    let leaf = t.find("zebra").unwrap();
    println!("{:?}", leaf);
}
