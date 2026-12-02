use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Display;
use std::rc::Rc;

type Handler = Box<dyn Fn(&Event) -> Option<String>>;

#[derive(Debug, Clone)]
enum Event { UserJoined(String), Message { from: String, text: String }, Left(String), Tick(u64) }

impl Event {
    fn topic(&self) -> &'static str {
        match self { Event::UserJoined(_) | Event::Left(_) => "presence", Event::Message { .. } => "chat", Event::Tick(_) => "clock" }
    }
}

#[derive(Default)]
struct Bus { handlers: BTreeMap<&'static str, Vec<(u32, Handler)>>, next_id: u32 }

impl Bus {
    fn subscribe<F>(&mut self, topic: &'static str, f: F) -> u32 where F: Fn(&Event) -> Option<String> + 'static {
        self.next_id += 1;
        self.handlers.entry(topic).or_default().push((self.next_id, Box::new(f)));
        self.next_id
    }
    fn unsubscribe(&mut self, id: u32) -> bool {
        let mut removed = false;
        for list in self.handlers.values_mut() {
            let before = list.len();
            list.retain(|(i, _)| *i != id);
            removed |= list.len() != before;
        }
        removed
    }
    fn publish(&self, e: &Event) -> Vec<String> {
        self.handlers.get(e.topic()).into_iter().flatten().filter_map(|(id, h)| h(e).map(|s| format!("[{id}] {s}"))).collect()
    }
}

trait Observer {
    fn notify(&self, what: &str) -> String;
    fn name(&self) -> String;
    fn notify_all<T: Display>(&self, items: &[T]) -> Vec<String> where Self: Sized {
        items.iter().map(|i| self.notify(&i.to_string())).collect()
    }
}

struct Printer { prefix: String }
struct Counter { seen: RefCell<u32> }

impl Observer for Printer {
    fn notify(&self, what: &str) -> String { format!("{}{}", self.prefix, what) }
    fn name(&self) -> String { "printer".into() }
}
impl Observer for Counter {
    fn notify(&self, what: &str) -> String {
        *self.seen.borrow_mut() += 1;
        format!("#{} {}", self.seen.borrow(), what.len())
    }
    fn name(&self) -> String { format!("counter({})", self.seen.borrow()) }
}

fn make_filter(word: &str) -> impl Fn(&Event) -> Option<String> {
    let word = word.to_lowercase();
    move |e| match e {
        Event::Message { from, text } if text.to_lowercase().contains(&word) => Some(format!("{from} mentioned {word}")),
        _ => None,
    }
}

fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C { move |x| g(f(x)) }

fn main() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let online = Rc::new(RefCell::new(Vec::<String>::new()));
    let mut bus = Bus::default();
    let l = Rc::clone(&log);
    bus.subscribe("chat", move |e| { l.borrow_mut().push(format!("{:?}", e)); None });
    let o = online.clone();
    bus.subscribe("presence", move |e| {
        let mut on = o.borrow_mut();
        match e {
            Event::UserJoined(u) => { on.push(u.clone()); Some(format!("{u} joined ({} online)", on.len())) }
            Event::Left(u) => { on.retain(|x| x != u); Some(format!("{u} left")) }
            _ => None,
        }
    });
    let rust_id = bus.subscribe("chat", make_filter("Rust"));
    let ticks = Rc::new(std::cell::Cell::new(0u64));
    let t = ticks.clone();
    bus.subscribe("clock", move |e| { if let Event::Tick(n) = e { t.set(t.get() + n); } (t.get() % 2 == 0).then(|| format!("even total {}", t.get())) });
    let events = vec![
        Event::UserJoined("ann".into()), Event::UserJoined("bo".into()),
        Event::Message { from: "ann".into(), text: "I love RUST".into() }, Event::Tick(3),
        Event::Message { from: "bo".into(), text: "python too".into() }, Event::Tick(1), Event::Left("ann".into()),
    ];
    for (i, e) in events.iter().enumerate() {
        if i == 5 { println!("unsubscribe rust filter: {} again: {}", bus.unsubscribe(rust_id), bus.unsubscribe(rust_id)); }
        for out in bus.publish(e) { println!("{i}: {out}"); }
    }
    println!("log {:#?}", log.borrow());
    println!("online {:?} rc count {}", online.borrow(), Rc::strong_count(&online));
    println!("handlers per topic {:?}", bus.handlers.iter().map(|(k, v)| (*k, v.len())).collect::<Vec<_>>());
    drop(bus);
    println!("rc count after drop {}", Rc::strong_count(&online));

    let observers: Vec<Box<dyn Observer>> = vec![Box::new(Printer { prefix: "> ".into() }), Box::new(Counter { seen: RefCell::new(0) })];
    for ob in &observers { println!("{} {}", ob.name(), ob.notify("ping")); }
    let p = Printer { prefix: "* ".into() };
    println!("{:?}", p.notify_all(&[1.5, 2.25]));
    let c = Counter { seen: RefCell::new(10) };
    println!("{:?} {}", c.notify_all(&["a", "bcd"]), c.name());
    let shared: Rc<dyn Observer> = Rc::new(Printer { prefix: "rc ".into() });
    let again = Rc::clone(&shared);
    println!("{} {}", again.notify("x"), Rc::strong_count(&shared));
    let inc_then_double = compose(|x: i32| x + 1, |y: i32| y * 2);
    let to_text = compose(inc_then_double, |z: i32| format!("<{z}>"));
    println!("{}", (1..4).map(&to_text).collect::<Vec<_>>().join(""));
    let mut fns: Vec<(&str, Box<dyn FnMut(i32) -> i32>)> = Vec::new();
    let mut total = 0;
    fns.push(("square", Box::new(|x| x * x)));
    fns.push(("accumulate", Box::new(move |x| { total += x; total })));
    for (name, f) in fns.iter_mut() { println!("{name}: {} {}", f(3), f(4)); }
}
