use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State { Idle, Collecting(u32), Dispensing { slot: char, change: u32 }, OutOfService }

#[derive(Debug, Clone, Copy)]
enum Input { Coin(u32), Select(char), Cancel, Service(bool), Take }

#[derive(Debug, PartialEq)]
enum Fault { BadCoin(u32), SoldOut(char), NoSuchSlot(char), Insufficient { price: u32, have: u32 }, Busy, Offline }

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            State::Idle => write!(f, "idle"),
            State::Collecting(c) => write!(f, "collecting {}.{:02}", c / 100, c % 100),
            State::Dispensing { slot, change } => write!(f, "dispensing {slot} (change {change})"),
            State::OutOfService => write!(f, "out of service"),
        }
    }
}

struct Machine { state: State, stock: BTreeMap<char, (&'static str, u32, u8)>, bank: u32, sales: Vec<(char, u32)> }

impl Machine {
    fn on(&mut self, input: Input) -> Result<Option<String>, Fault> {
        use State::*;
        let (next, out) = match (self.state, input) {
            (OutOfService, Input::Service(false)) => (Idle, Some("back in service".to_string())),
            (OutOfService, _) => return Err(Fault::Offline),
            (_, Input::Service(true)) => (OutOfService, Some(format!("refund {}", self.credit()))),
            (Idle | Collecting(_), Input::Coin(c)) => {
                if ![5, 10, 25, 100].contains(&c) { return Err(Fault::BadCoin(c)); }
                (Collecting(self.credit() + c), None)
            }
            (Collecting(have), Input::Select(slot)) => {
                let (name, price, count) = self.stock.get_mut(&slot).ok_or(Fault::NoSuchSlot(slot))?;
                if *count == 0 { return Err(Fault::SoldOut(slot)); }
                if have < *price { return Err(Fault::Insufficient { price: *price, have }); }
                *count -= 1;
                let msg = format!("vend {} for {}", name, price);
                self.bank += *price;
                self.sales.push((slot, *price));
                (Dispensing { slot, change: have - *price }, Some(msg))
            }
            (Idle, Input::Select(slot)) => {
                let price = self.stock.get(&slot).map(|s| s.1).ok_or(Fault::NoSuchSlot(slot))?;
                return Err(Fault::Insufficient { price, have: 0 });
            }
            (Collecting(have), Input::Cancel) => (Idle, Some(format!("returned {}", have))),
            (Dispensing { change, .. }, Input::Take) => (Idle, if change > 0 { Some(format!("change {}", change)) } else { None }),
            (Dispensing { .. }, _) => return Err(Fault::Busy),
            (s, i) => (s, Some(format!("ignored {:?}", i))),
        };
        self.state = next;
        Ok(out)
    }
    fn credit(&self) -> u32 { if let State::Collecting(c) = self.state { c } else { 0 } }
}

fn main() {
    let mut m = Machine { state: State::Idle, stock: BTreeMap::new(), bank: 0, sales: vec![] };
    m.stock.insert('A', ("cola", 125, 2));
    m.stock.insert('B', ("chips", 90, 1));
    m.stock.insert('C', ("gum", 35, 0));
    let script = [
        Input::Select('A'), Input::Coin(100), Input::Coin(3), Input::Select('A'), Input::Coin(25),
        Input::Select('A'), Input::Coin(5), Input::Take, Input::Coin(100), Input::Select('C'),
        Input::Select('Z'), Input::Select('B'), Input::Coin(10), Input::Take, Input::Take,
        Input::Coin(25), Input::Service(true), Input::Coin(25), Input::Service(false), Input::Cancel,
        Input::Coin(100), Input::Coin(25), Input::Select('A'), Input::Take, Input::Coin(100), Input::Coin(100), Input::Select('A'), Input::Cancel,
    ];
    for (i, input) in script.iter().enumerate() {
        let before = m.state;
        let res = m.on(*input);
        let shown = match &res {
            Ok(Some(msg)) => msg.clone(),
            Ok(None) => String::from("-"),
            Err(f) => format!("FAULT {:?}", f),
        };
        println!("{:>2} {:<16} {:<28} -> {:<24} {}", i, format!("{:?}", input), before.to_string(), m.state.to_string(), shown);
    }
    println!("bank {} sales {:?}", m.bank, m.sales);
    for (slot, (name, price, left)) in &m.stock { println!("{slot}: {name:<6}{price:>4}{left:>3}"); }
    assert_eq!(m.state, State::Idle, "machine should end idle");
    let res = std::panic::catch_unwind(|| { let s = State::Collecting(1); assert_eq!(s, State::Idle, "custom {}", 7); });
    println!("caught: {}", res.is_err());
}
