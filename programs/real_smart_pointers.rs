use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
enum List {
    Cons(i32, Rc<List>),
    Nil,
}

use List::{Cons, Nil};

impl List {
    fn sum(&self) -> i32 {
        match self {
            Cons(v, rest) => v + rest.sum(),
            Nil => 0,
        }
    }
}

pub trait Messenger {
    fn send(&self, msg: &str);
}

pub struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    value: usize,
    max: usize,
}

impl<'a, T> LimitTracker<'a, T>
where
    T: Messenger,
{
    pub fn new(messenger: &'a T, max: usize) -> LimitTracker<'a, T> {
        LimitTracker { messenger, value: 0, max }
    }

    pub fn set_value(&mut self, value: usize) {
        self.value = value;
        let percentage_of_max = self.value as f64 / self.max as f64;
        if percentage_of_max >= 1.0 {
            self.messenger.send("Error: You are over your quota!");
        } else if percentage_of_max >= 0.9 {
            self.messenger.send("Urgent warning: You've used up over 90% of your quota!");
        } else if percentage_of_max >= 0.75 {
            self.messenger.send("Warning: You've used up over 75% of your quota!");
        }
    }
}

struct MockMessenger {
    sent_messages: RefCell<Vec<String>>,
}

impl Messenger for MockMessenger {
    fn send(&self, message: &str) {
        self.sent_messages.borrow_mut().push(String::from(message));
    }
}

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("dropping node {}", self.value);
    }
}

fn depth(node: &Rc<Node>) -> usize {
    match node.parent.borrow().upgrade() {
        Some(p) => 1 + depth(&p),
        None => 0,
    }
}

#[derive(Debug)]
enum MList {
    MCons(Rc<RefCell<i32>>, Rc<MList>),
    MNil,
}

fn main() {
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    println!("count after creating a = {}", Rc::strong_count(&a));
    let b = Cons(3, Rc::clone(&a));
    println!("count after creating b = {}", Rc::strong_count(&a));
    {
        let c = Cons(4, Rc::clone(&a));
        println!("count after creating c = {} sum c = {}", Rc::strong_count(&a), c.sum());
    }
    println!("count after c goes out of scope = {}", Rc::strong_count(&a));
    println!("{:?} sum={}", b, b.sum());

    let mock = MockMessenger { sent_messages: RefCell::new(vec![]) };
    let mut tracker = LimitTracker::new(&mock, 100);
    for v in [10, 80, 95, 100, 120] {
        tracker.set_value(v);
    }
    println!("{} messages: {:#?}", mock.sent_messages.borrow().len(), mock.sent_messages.borrow());

    let value = Rc::new(RefCell::new(5));
    let shared = Rc::new(MList::MCons(Rc::clone(&value), Rc::new(MList::MNil)));
    let l1 = MList::MCons(Rc::new(RefCell::new(3)), Rc::clone(&shared));
    let l2 = MList::MCons(Rc::new(RefCell::new(4)), Rc::clone(&shared));
    *value.borrow_mut() += 10;
    println!("a after = {shared:?}");
    println!("b after = {l1:?}");
    println!("c after = {l2:?}");

    let leaf = Rc::new(Node { value: 3, parent: RefCell::new(Weak::new()), children: RefCell::new(vec![]) });
    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade().map(|p| p.value));
    {
        let branch = Rc::new(Node { value: 5, parent: RefCell::new(Weak::new()), children: RefCell::new(vec![Rc::clone(&leaf)]) });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        let twig = Rc::new(Node { value: 7, parent: RefCell::new(Rc::downgrade(&leaf)), children: RefCell::new(vec![]) });
        leaf.children.borrow_mut().push(Rc::clone(&twig));
        println!("branch strong = {}, weak = {}", Rc::strong_count(&branch), Rc::weak_count(&branch));
        println!("leaf strong = {}, weak = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf));
        println!("twig depth = {}", depth(&twig));
        println!("leaf parent = {:?}", leaf.parent.borrow().upgrade().map(|p| p.value));
        let kids: Vec<i32> = branch.children.borrow().iter().map(|c| c.value).collect();
        println!("branch kids {kids:?}");
    }
    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade());
    println!("leaf strong = {}, weak = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf));
    let boxed: Box<[i32]> = vec![1, 2, 3].into_boxed_slice();
    let b2 = Box::new(5);
    println!("{:?} {} {}", boxed, *b2 + 1, boxed.len());
    let cell = RefCell::new(vec![1]);
    {
        let r1 = cell.borrow();
        println!("try_borrow_mut while borrowed: {}", cell.try_borrow_mut().is_err());
        println!("{:?}", r1);
    }
    cell.borrow_mut().push(2);
    println!("{:?}", cell);
    println!("end of main");
}
