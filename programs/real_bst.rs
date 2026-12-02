use std::cmp::Ordering;
use std::fmt::Debug;

#[derive(Debug)]
struct Node<K, V> { key: K, val: V, left: Tree<K, V>, right: Tree<K, V> }
type Tree<K, V> = Option<Box<Node<K, V>>>;

#[derive(Debug)]
struct Bst<K, V> { root: Tree<K, V>, len: usize }

impl<K: Ord + Debug + Clone, V: Debug> Bst<K, V> {
    fn new() -> Self { Bst { root: None, len: 0 } }
    fn insert(&mut self, key: K, val: V) -> Option<V> {
        let mut cur = &mut self.root;
        while let Some(node) = cur {
            match key.cmp(&node.key) {
                Ordering::Less => cur = &mut node.left,
                Ordering::Greater => cur = &mut node.right,
                Ordering::Equal => return Some(std::mem::replace(&mut node.val, val)),
            }
        }
        *cur = Some(Box::new(Node { key, val, left: None, right: None }));
        self.len += 1;
        None
    }
    fn get(&self, key: &K) -> Option<&V> {
        let mut cur = self.root.as_ref();
        while let Some(n) = cur {
            cur = match key.cmp(&n.key) {
                Ordering::Less => n.left.as_ref(),
                Ordering::Greater => n.right.as_ref(),
                Ordering::Equal => return Some(&n.val),
            };
        }
        None
    }
    fn remove(&mut self, key: &K) -> Option<V> {
        fn take_min<K, V>(tree: &mut Tree<K, V>) -> Box<Node<K, V>> {
            if tree.as_ref().unwrap().left.is_some() { return take_min(&mut tree.as_mut().unwrap().left); }
            let mut node = tree.take().unwrap();
            *tree = node.right.take();
            node
        }
        fn rec<K: Ord, V>(tree: &mut Tree<K, V>, key: &K) -> Option<V> {
            let node = tree.as_mut()?;
            match key.cmp(&node.key) {
                Ordering::Less => rec(&mut node.left, key),
                Ordering::Greater => rec(&mut node.right, key),
                Ordering::Equal => {
                    let mut boxed = tree.take().unwrap();
                    *tree = match (boxed.left.take(), boxed.right.take()) {
                        (None, None) => None,
                        (Some(l), None) => Some(l),
                        (None, Some(r)) => Some(r),
                        (Some(l), Some(r)) => {
                            let mut right = Some(r);
                            let mut succ = take_min(&mut right);
                            succ.left = Some(l);
                            succ.right = right;
                            Some(succ)
                        }
                    };
                    Some(boxed.val)
                }
            }
        }
        let r = rec(&mut self.root, key);
        if r.is_some() { self.len -= 1; }
        r
    }
    fn height(&self) -> usize {
        fn h<K, V>(t: &Tree<K, V>) -> usize { t.as_ref().map_or(0, |n| 1 + h(&n.left).max(h(&n.right))) }
        h(&self.root)
    }
    fn inorder(&self) -> Vec<(&K, &V)> {
        let mut out = Vec::with_capacity(self.len);
        let mut stack: Vec<&Node<K, V>> = Vec::new();
        let mut cur = self.root.as_deref();
        while cur.is_some() || !stack.is_empty() {
            while let Some(n) = cur { stack.push(n); cur = n.left.as_deref(); }
            let n = stack.pop().unwrap();
            out.push((&n.key, &n.val));
            cur = n.right.as_deref();
        }
        out
    }
    fn preorder(&self) -> Vec<K> {
        fn go<K: Clone, V>(t: &Tree<K, V>, out: &mut Vec<K>) {
            if let Some(n) = t { out.push(n.key.clone()); go(&n.left, out); go(&n.right, out); }
        }
        let mut v = vec![];
        go(&self.root, &mut v);
        v
    }
    fn postorder(&self) -> Vec<K> {
        fn go<K: Clone, V>(t: &Tree<K, V>, out: &mut Vec<K>) {
            let Some(n) = t else { return };
            go(&n.left, out);
            go(&n.right, out);
            out.push(n.key.clone());
        }
        let mut v = vec![];
        go(&self.root, &mut v);
        v
    }
    fn levels(&self) -> Vec<Vec<K>> {
        let mut out = vec![];
        let mut level: Vec<&Node<K, V>> = self.root.iter().map(|b| &**b).collect();
        while !level.is_empty() {
            out.push(level.iter().map(|n| n.key.clone()).collect());
            level = level.iter().flat_map(|n| [n.left.as_deref(), n.right.as_deref()]).flatten().collect();
        }
        out
    }
    fn range_count(&self, lo: &K, hi: &K) -> usize { self.inorder().iter().filter(|(k, _)| *k >= lo && *k <= hi).count() }
}

fn main() {
    let mut t = Bst::new();
    for k in [50, 30, 70, 20, 40, 60, 80, 35, 45, 65] { t.insert(k, format!("v{k}")); }
    println!("len {} height {}", t.len, t.height());
    println!("inorder {:?}", t.inorder().iter().map(|(k, _)| **k).collect::<Vec<_>>());
    println!("preorder {:?}", t.preorder());
    println!("postorder {:?}", t.postorder());
    println!("levels {:?}", t.levels());
    println!("replace 40 -> {:?}", t.insert(40, "forty".to_string()));
    println!("get 40 {:?}, get 99 {:?}", t.get(&40), t.get(&99));
    for k in [20, 30, 50, 99, 70] {
        println!("remove {k}: {:?} -> levels {:?}", t.remove(&k), t.levels());
    }
    println!("len {} height {} range[35,65]={}", t.len, t.height(), t.range_count(&35, &65));
    let mut words: Bst<&str, usize> = Bst::new();
    for (i, w) in "the quick brown fox jumps over the lazy dog".split(' ').enumerate() {
        if let Some(prev) = words.insert(w, i) { println!("dup {w} (was {prev})"); }
    }
    println!("{:?}", words.inorder());
    let mut skew: Bst<u32, ()> = Bst::new();
    for i in 0..200 { skew.insert(i, ()); }
    println!("skewed height {}", skew.height());
    for i in (0..200).step_by(2) { skew.remove(&i); }
    println!("after removals len {} height {}", skew.len, skew.height());
    let small: Bst<i8, char> = { let mut b = Bst::new(); b.insert(1, 'a'); b };
    println!("{:?}", small);
}
