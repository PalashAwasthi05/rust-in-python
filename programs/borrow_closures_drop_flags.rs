use std::collections::HashMap;

struct Guard<'a>(&'a mut i32);

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        *self.0 += 1;
        println!("guard dropped");
    }
}

fn consume(_guard: Guard) {
    println!("consumed");
}

fn first_of<'a>(v: &'a Vec<i32>) -> Box<dyn Fn() -> &'a i32 + 'a> {
    Box::new(move || &v[0])
}

fn main() {
    let mut v = vec![1, 2];
    {
        let get = || &v[1];
        println!("closure ref {}", get());
    }
    let copied = {
        let get = || &v[0];
        *get()
    };
    v.push(copied);
    let words = String::from("hello world");
    let head = || words.split(' ').next().unwrap();
    println!("head {}", head());
    {
        let f = first_of(&v);
        println!("boxed {}", f());
    }
    v.push(9);
    println!("{:?}", v);

    let mut x = 1;
    let y = 2;
    let mut z = 3;
    {
        let ((a, b), c) = ((&mut x, &y), &mut z);
        *a += *b;
        *c += 1;
    }
    x += 10;
    println!("{} {}", x, z);

    let mut counter = 0;
    for round in 0..2 {
        let guard = Guard(&mut counter);
        if round == 1 {
            consume(guard);
        }
        println!("round {}", round);
    }
    println!("counter {}", counter);

    let items = vec![(1, "a"), (2, "b"), (1, "c")];
    let mut by_key: HashMap<i32, Vec<&(i32, &str)>> = HashMap::new();
    for it in &items {
        by_key.entry(it.0).or_default().push(it);
    }
    let mut keys: Vec<_> = by_key.iter().map(|(k, v)| (*k, v.len())).collect();
    keys.sort();
    println!("{:?} {}", keys, items.len());
}
