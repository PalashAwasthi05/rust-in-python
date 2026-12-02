use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    val: i32,
    next: Option<Rc<RefCell<Node>>>,
    prev: Option<Weak<RefCell<Node>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("drop node {}", self.val);
    }
}

struct DList {
    head: Option<Rc<RefCell<Node>>>,
    tail: Option<Rc<RefCell<Node>>>,
    len: usize,
}

impl DList {
    fn new() -> Self { DList { head: None, tail: None, len: 0 } }
    fn push_back(&mut self, val: i32) {
        let node = Rc::new(RefCell::new(Node { val, next: None, prev: None }));
        match self.tail.take() {
            Some(old) => {
                node.borrow_mut().prev = Some(Rc::downgrade(&old));
                old.borrow_mut().next = Some(Rc::clone(&node));
                self.tail = Some(node);
            }
            None => {
                self.head = Some(node.clone());
                self.tail = Some(node);
            }
        }
        self.len += 1;
    }
    fn push_front(&mut self, val: i32) {
        let node = Rc::new(RefCell::new(Node { val, next: self.head.clone(), prev: None }));
        if let Some(h) = &self.head {
            h.borrow_mut().prev = Some(Rc::downgrade(&node));
        } else {
            self.tail = Some(node.clone());
        }
        self.head = Some(node);
        self.len += 1;
    }
    fn pop_front(&mut self) -> Option<i32> {
        self.head.take().map(|old| {
            match old.borrow_mut().next.take() {
                Some(next) => {
                    next.borrow_mut().prev = None;
                    self.head = Some(next);
                }
                None => { self.tail = None; }
            }
            self.len -= 1;
            let v = old.borrow().val;
            v
        })
    }
    fn forward(&self) -> Vec<i32> {
        let mut out = vec![];
        let mut cur = self.head.clone();
        while let Some(n) = cur {
            out.push(n.borrow().val);
            cur = n.borrow().next.clone();
        }
        out
    }
    fn backward(&self) -> Vec<i32> {
        let mut out = vec![];
        let mut cur = self.tail.clone();
        while let Some(n) = cur {
            out.push(n.borrow().val);
            cur = n.borrow().prev.as_ref().and_then(|w| w.upgrade());
        }
        out
    }
}

#[derive(Debug)]
struct TreeNode {
    name: String,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

impl Drop for TreeNode {
    fn drop(&mut self) { println!("drop tree {}", self.name); }
}

fn tnode(name: &str) -> Rc<TreeNode> {
    Rc::new(TreeNode { name: name.into(), parent: RefCell::new(Weak::new()), children: RefCell::new(vec![]) })
}

fn adopt(parent: &Rc<TreeNode>, child: Rc<TreeNode>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(child);
}

fn path(node: &Rc<TreeNode>) -> String {
    let mut parts = vec![node.name.clone()];
    let mut cur = node.parent.borrow().upgrade();
    while let Some(p) = cur {
        parts.push(p.name.clone());
        cur = p.parent.borrow().upgrade();
    }
    parts.reverse();
    parts.join("/")
}

fn main() {
    let mut list = DList::new();
    for i in 1..=3 { list.push_back(i * 10); }
    list.push_front(5);
    println!("fwd {:?} back {:?} len {}", list.forward(), list.backward(), list.len);
    println!("pop {:?}", list.pop_front());
    println!("fwd {:?} back {:?}", list.forward(), list.backward());
    if let Some(h) = &list.head {
        println!("head strong={} weak={}", Rc::strong_count(h), Rc::weak_count(h));
    }
    if let Some(t) = &list.tail {
        println!("tail strong={} weak={}", Rc::strong_count(t), Rc::weak_count(t));
        let r = t.try_borrow_mut();
        println!("try_borrow_mut ok: {}", r.is_ok());
    }
    {
        let h = list.head.as_ref().unwrap();
        let _b = h.borrow();
        println!("while borrowed, try_borrow_mut fails: {}", h.try_borrow_mut().is_err());
    }
    drop(list);
    println!("list dropped");

    let root = tnode("root");
    let usr = tnode("usr");
    let bin = tnode("bin");
    let local = tnode("local");
    adopt(&usr, local.clone());
    adopt(&root, usr.clone());
    adopt(&root, bin);
    println!("{}", path(&local));
    println!("root strong={} weak={}", Rc::strong_count(&root), Rc::weak_count(&root));
    println!("usr strong={} weak={}", Rc::strong_count(&usr), Rc::weak_count(&usr));
    let names: Vec<String> = root.children.borrow().iter().map(|c| c.name.to_uppercase()).collect();
    println!("children {:?}", names);
    let weak_root = Rc::downgrade(&root);
    drop(usr);
    drop(local);
    println!("dropping root");
    drop(root);
    println!("weak upgrade after drop: {:?}", weak_root.upgrade().map(|r| r.name.clone()));
    let shared = Rc::new(RefCell::new(vec![1, 2]));
    let other = Rc::clone(&shared);
    other.borrow_mut().push(3);
    shared.borrow_mut().iter_mut().for_each(|x| *x *= 2);
    println!("{:?} ptr_eq={}", shared.borrow(), Rc::ptr_eq(&shared, &other));
    let unwrapped = Rc::try_unwrap(shared);
    println!("try_unwrap while shared: {}", unwrapped.is_err());
    let inner = Rc::try_unwrap(unwrapped.unwrap_err()).ok();
    println!("{:?}", inner);
    println!("end of main");
}
