use std::fmt;

enum List {
    Cons(u32, Box<List>),
    Nil,
}

use crate::List::*;

impl List {
    fn new() -> List {
        Nil
    }

    fn prepend(self, elem: u32) -> List {
        Cons(elem, Box::new(self))
    }

    fn len(&self) -> u32 {
        match *self {
            Cons(_, ref tail) => 1 + tail.len(),
            Nil => 0,
        }
    }

    fn stringify(&self) -> String {
        match *self {
            Cons(head, ref tail) => format!("{}, {}", head, tail.stringify()),
            Nil => format!("Nil"),
        }
    }
}

#[derive(Debug)]
struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

#[derive(Debug)]
pub struct Stack<T> {
    head: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { head: None, len: 0 }
    }

    pub fn push(&mut self, value: T) {
        let old = self.head.take();
        self.head = Some(Box::new(Node { value, next: old }));
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            self.len -= 1;
            node.value
        })
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|n| &n.value)
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|n| &mut n.value)
    }

    pub fn reverse(&mut self) {
        let mut prev: Option<Box<Node<T>>> = None;
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
            node.next = prev;
            prev = Some(node);
        }
        self.head = prev;
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter { next: self.head.as_deref() }
    }
}

pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.value
        })
    }
}

impl<T: fmt::Display> fmt::Display for Stack<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[")?;
        for (i, v) in self.iter().enumerate() {
            if i > 0 {
                write!(f, " -> ")?;
            }
            write!(f, "{v}")?;
        }
        write!(f, "]")
    }
}

impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        let mut cur = self.head.take();
        let mut n = 0;
        while let Some(mut node) = cur {
            cur = node.next.take();
            n += 1;
        }
        if n > 0 {
            println!("dropped stack with {n} nodes");
        }
    }
}

fn main() {
    let mut list = List::new();
    list = list.prepend(1);
    list = list.prepend(2);
    list = list.prepend(3);
    println!("linked list has length: {}", list.len());
    println!("{}", list.stringify());

    let mut stack = Stack::new();
    for i in 1..=5 {
        stack.push(i * 10);
    }
    println!("{stack} len={} peek={:?}", stack.len, stack.peek());
    if let Some(top) = stack.peek_mut() {
        *top += 1;
    }
    println!("pop {:?} pop {:?}", stack.pop(), stack.pop());
    stack.reverse();
    println!("reversed {stack}");
    let total: i32 = stack.iter().sum();
    let doubled: Vec<i32> = stack.iter().map(|v| v * 2).collect();
    println!("total {total} doubled {doubled:?} max {:?}", stack.iter().max());
    let mut words: Stack<String> = Stack::new();
    for w in "the quick brown fox".split(' ') {
        words.push(w.to_string());
    }
    println!("{words}");
    while let Some(w) = words.pop() {
        if w.len() == 5 {
            break;
        }
        print!("{w} ");
    }
    println!();
    let small: Stack<u8> = Stack::new();
    println!("{small:?} {:?}", small.peek());
    let mut one = Stack::new();
    one.push('x');
    println!("{:?}", one);
}
