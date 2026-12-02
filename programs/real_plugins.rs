use std::any::Any;
use std::collections::BTreeMap;
use std::fmt::Debug;

trait Plugin: Any + Debug {
    fn name(&self) -> &str;
    fn priority(&self) -> i32 { 0 }
    fn handle(&mut self, event: &Event) -> Option<String>;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn configure<K: Into<String>>(&mut self, key: K, value: &str) where Self: Sized {
        println!("{} ignores {}={}", self.name(), key.into(), value);
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Event { Start, Message(String), Tick(u32), Stop }

#[derive(Debug, Default)]
struct Logger { lines: Vec<String> }

#[derive(Debug)]
struct Counter { ticks: u32, limit: u32 }

#[derive(Debug)]
struct Censor { banned: Vec<&'static str>, hits: usize }

impl Plugin for Logger {
    fn name(&self) -> &str { "logger" }
    fn priority(&self) -> i32 { -10 }
    fn handle(&mut self, e: &Event) -> Option<String> {
        self.lines.push(format!("{:?}", e));
        None
    }
    fn as_any(&self) -> &dyn Any { self }
    fn as_any_mut(&mut self) -> &mut dyn Any { self }
}

impl Plugin for Counter {
    fn name(&self) -> &str { "counter" }
    fn handle(&mut self, e: &Event) -> Option<String> {
        if let Event::Tick(n) = e {
            self.ticks += n;
            if self.ticks >= self.limit {
                return Some(format!("limit {} reached ({})", self.limit, self.ticks));
            }
        }
        None
    }
    fn as_any(&self) -> &dyn Any { self }
    fn as_any_mut(&mut self) -> &mut dyn Any { self }
    fn configure<K: Into<String>>(&mut self, key: K, value: &str) {
        let k = key.into();
        if k == "limit" { self.limit = value.parse().unwrap_or(self.limit); }
        println!("counter configured {k} -> limit={}", self.limit);
    }
}

impl Plugin for Censor {
    fn name(&self) -> &str { "censor" }
    fn priority(&self) -> i32 { 5 }
    fn handle(&mut self, e: &Event) -> Option<String> {
        match e {
            Event::Message(m) => {
                let found: Vec<_> = self.banned.iter().filter(|b| m.contains(*b)).collect();
                if found.is_empty() { return None; }
                self.hits += found.len();
                let mut clean = m.clone();
                for b in &found { clean = clean.replace(**b, &"*".repeat(b.len())); }
                Some(clean)
            }
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn Any { self }
    fn as_any_mut(&mut self) -> &mut dyn Any { self }
}

fn describe(value: &dyn Any) -> String {
    if let Some(i) = value.downcast_ref::<i32>() {
        format!("i32 {}", i)
    } else if let Some(s) = value.downcast_ref::<String>() {
        format!("String {:?}", s)
    } else if let Some(s) = value.downcast_ref::<&str>() {
        format!("&str {}", s)
    } else if value.is::<Vec<u8>>() {
        "some bytes".to_string()
    } else {
        "unknown".into()
    }
}

fn main() {
    let mut plugins: Vec<Box<dyn Plugin>> = vec![
        Box::new(Counter { ticks: 0, limit: 10 }),
        Box::new(Logger::default()),
        Box::new(Censor { banned: vec!["darn", "heck"], hits: 0 }),
    ];
    let mut c = Counter { ticks: 0, limit: 1 };
    c.configure("limit", "7");
    let mut l = Logger::default();
    l.configure(String::from("level"), "debug");
    plugins.push(Box::new(c));
    plugins.sort_by_key(|p| std::cmp::Reverse(p.priority()));
    println!("order: {:?}", plugins.iter().map(|p| p.name()).collect::<Vec<_>>());

    let events = vec![Event::Start, Event::Tick(3), Event::Message("oh heck, darn it".into()),
                      Event::Tick(5), Event::Message("fine".into()), Event::Tick(4), Event::Stop];
    let mut outputs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for e in &events {
        for p in plugins.iter_mut() {
            if let Some(out) = p.handle(e) {
                outputs.entry(p.name().to_owned()).or_default().push(out);
            }
        }
    }
    println!("{:#?}", outputs);

    for p in &plugins {
        if let Some(log) = p.as_any().downcast_ref::<Logger>() {
            println!("logger saw {} events, last={:?}", log.lines.len(), log.lines.last());
        } else if let Some(c) = p.as_any().downcast_ref::<Counter>() {
            println!("counter ticks={} limit={}", c.ticks, c.limit);
        } else {
            println!("other plugin: {:?}", p);
        }
    }
    for p in plugins.iter_mut() {
        if let Some(cs) = p.as_any_mut().downcast_mut::<Censor>() {
            cs.banned.push("fine");
            cs.hits *= 10;
        }
    }
    println!("{:?}", plugins.iter().find(|p| p.name() == "censor"));

    let values: Vec<Box<dyn Any>> = vec![Box::new(42i32), Box::new(String::from("hi")), Box::new("static"), Box::new(vec![1u8]), Box::new(1.5f64)];
    for v in &values { println!("{}", describe(v.as_ref())); }
    let b: Box<dyn Any> = Box::new(7u64);
    match b.downcast::<u64>() {
        Ok(n) => println!("owned u64 {}", *n + 1),
        Err(_) => println!("not u64"),
    }
    let b2: Box<dyn Any> = Box::new('x');
    println!("downcast char as u8 fails: {}", b2.downcast::<u8>().is_err());
}
