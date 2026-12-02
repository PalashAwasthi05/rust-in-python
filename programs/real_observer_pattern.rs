use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

trait Observer {
    fn notify(&self, topic: &str, value: f64);
    fn id(&self) -> u32;
}

#[derive(Default)]
struct Bus {
    subscribers: RefCell<BTreeMap<String, Vec<Weak<dyn Observer>>>>,
    delivered: Cell<u32>,
}

impl Bus {
    fn subscribe(&self, topic: &str, obs: &Rc<dyn Observer>) {
        self.subscribers.borrow_mut().entry(topic.to_string()).or_default().push(Rc::downgrade(obs));
    }

    fn publish(&self, topic: &str, value: f64) -> usize {
        let mut subs = self.subscribers.borrow_mut();
        let Some(list) = subs.get_mut(topic) else {
            return 0;
        };
        list.retain(|w| w.strong_count() > 0);
        let live: Vec<Rc<dyn Observer>> = list.iter().filter_map(Weak::upgrade).collect();
        drop(subs);
        for o in &live {
            o.notify(topic, value);
            self.delivered.set(self.delivered.get() + 1);
        }
        live.len()
    }
}

struct Logger {
    id: u32,
    log: RefCell<Vec<String>>,
}

impl Observer for Logger {
    fn notify(&self, topic: &str, value: f64) {
        self.log.borrow_mut().push(format!("{topic}={value}"));
    }
    fn id(&self) -> u32 {
        self.id
    }
}

struct Stats {
    id: u32,
    count: Cell<u32>,
    sum: Cell<f64>,
    max: Cell<Option<f64>>,
}

impl Observer for Stats {
    fn notify(&self, _topic: &str, value: f64) {
        self.count.set(self.count.get() + 1);
        self.sum.set(self.sum.get() + value);
        self.max.set(Some(self.max.get().map_or(value, |m| m.max(value))));
    }
    fn id(&self) -> u32 {
        self.id
    }
}

impl Drop for Stats {
    fn drop(&mut self) {
        println!("stats {} dropped after {} events", self.id, self.count.get());
    }
}

fn main() {
    let bus = Bus::default();
    let logger = Rc::new(Logger { id: 1, log: RefCell::new(vec![]) });
    let logger_dyn: Rc<dyn Observer> = logger.clone();
    bus.subscribe("temp", &logger_dyn);
    bus.subscribe("humidity", &logger_dyn);
    {
        let stats: Rc<dyn Observer> = Rc::new(Stats { id: 2, count: Cell::new(0), sum: Cell::new(0.0), max: Cell::new(None) });
        bus.subscribe("temp", &stats);
        for t in [20.5, 22.0, 19.25] {
            println!("temp {t} -> {} subscribers", bus.publish("temp", t));
        }
        println!("stats id {} strong {} weak {}", stats.id(), Rc::strong_count(&stats), Rc::weak_count(&stats));
    }
    println!("temp 30 -> {} subscribers", bus.publish("temp", 30.0));
    println!("humidity -> {}", bus.publish("humidity", 0.4));
    println!("pressure -> {}", bus.publish("pressure", 1.0));
    println!("log: {:?}", logger.log.borrow());
    println!("delivered {}", bus.delivered.get());
    let topics: Vec<(String, usize)> = bus.subscribers.borrow().iter().map(|(k, v)| (k.clone(), v.len())).collect();
    println!("{topics:?}");
    drop(logger_dyn);
    println!("logger strong {}", Rc::strong_count(&logger));
    let shared = Rc::new(Cell::new(0));
    let counters: Vec<Box<dyn Fn() -> i32>> = (1..=3)
        .map(|step| {
            let s = Rc::clone(&shared);
            Box::new(move || {
                s.set(s.get() + step);
                s.get()
            }) as Box<dyn Fn() -> i32>
        })
        .collect();
    let results: Vec<i32> = counters.iter().chain(counters.iter().rev()).map(|f| f()).collect();
    println!("{results:?} final {} rc {}", shared.get(), Rc::strong_count(&shared));
    let c = Cell::new(5);
    let old = c.replace(7);
    println!("{old} {} {}", c.get(), c.take());
}
