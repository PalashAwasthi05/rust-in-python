use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::rc::{Rc, Weak};

struct Vertex {
    name: String,
    edges: RefCell<Vec<Rc<Vertex>>>,
    back: RefCell<Vec<Weak<Vertex>>>,
}

impl Drop for Vertex {
    fn drop(&mut self) {
        let live_back = self.back.borrow().iter().filter(|w| w.upgrade().is_some()).count();
        println!("drop {} (out={}, live back={})", self.name, self.edges.borrow().len(), live_back);
    }
}

struct Graph { vertices: Vec<Rc<Vertex>>, index: HashMap<String, usize> }

impl Graph {
    fn new(names: &[&str]) -> Graph {
        let vertices: Vec<Rc<Vertex>> = names.iter().map(|n| Rc::new(Vertex { name: n.to_string(), edges: RefCell::new(vec![]), back: RefCell::new(vec![]) })).collect();
        let index = names.iter().enumerate().map(|(i, n)| (n.to_string(), i)).collect();
        Graph { vertices, index }
    }
    fn get(&self, n: &str) -> &Rc<Vertex> { &self.vertices[self.index[n]] }
    fn connect(&self, a: &str, b: &str) {
        let (va, vb) = (self.get(a), self.get(b));
        va.edges.borrow_mut().push(Rc::clone(vb));
        vb.back.borrow_mut().push(Rc::downgrade(va));
    }
    fn bfs(&self, start: &str) -> Vec<(String, usize)> {
        let mut seen = BTreeSet::new();
        let mut q = VecDeque::from([(Rc::clone(self.get(start)), 0)]);
        let mut out = vec![];
        while let Some((v, d)) = q.pop_front() {
            if !seen.insert(v.name.clone()) { continue; }
            out.push((v.name.clone(), d));
            for n in v.edges.borrow().iter() { q.push_back((n.clone(), d + 1)); }
        }
        out
    }
    fn topo(&self) -> Result<Vec<String>, String> {
        let mut indeg: HashMap<&str, usize> = self.vertices.iter().map(|v| (v.name.as_str(), v.back.borrow().len())).collect();
        let mut ready: BTreeSet<&str> = indeg.iter().filter(|(_, &d)| d == 0).map(|(n, _)| *n).collect();
        let mut order = vec![];
        while let Some(n) = ready.pop_first() {
            order.push(n.to_string());
            for m in self.get(n).edges.borrow().iter() {
                let d = indeg.get_mut(m.name.as_str()).unwrap();
                *d -= 1;
                if *d == 0 { ready.insert(self.vertices[self.index[&m.name]].name.as_str()); }
            }
        }
        if order.len() == self.vertices.len() { Ok(order) } else { Err(format!("cycle among {} vertices", self.vertices.len() - order.len())) }
    }
    fn parents(&self, n: &str) -> Vec<String> {
        self.get(n).back.borrow().iter().filter_map(Weak::upgrade).map(|v| v.name.clone()).collect()
    }
}

fn main() {
    let g = Graph::new(&["shirt", "tie", "jacket", "belt", "pants", "shoes", "socks", "watch"]);
    for (a, b) in [("shirt", "tie"), ("tie", "jacket"), ("shirt", "belt"), ("belt", "jacket"), ("pants", "belt"), ("pants", "shoes"), ("socks", "shoes")] {
        g.connect(a, b);
    }
    println!("bfs from shirt {:?}", g.bfs("shirt"));
    println!("topo {:?}", g.topo());
    println!("parents of jacket {:?}", g.parents("jacket"));
    let counts: Vec<(String, usize, usize)> = g.vertices.iter().map(|v| (v.name.clone(), Rc::strong_count(v), Rc::weak_count(v))).collect();
    println!("{:?}", counts);
    {
        let g2 = Graph::new(&["a", "b", "c"]);
        g2.connect("a", "b");
        g2.connect("b", "c");
        g2.connect("c", "a");
        println!("cyclic topo {:?}", g2.topo());
        let a = Rc::clone(g2.get("a"));
        a.edges.borrow_mut().clear();
        println!("broke cycle; dropping g2");
    }
    println!("after g2 scope");
    let pants = Rc::downgrade(g.get("pants"));
    println!("pants alive {}", pants.upgrade().is_some());
    drop(g);
    println!("pants alive after drop {} strong={}", pants.upgrade().is_some(), pants.strong_count());
}
