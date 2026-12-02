use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Coin {
    Nickel = 5,
    Dime = 10,
    Quarter = 25,
    Dollar = 100,
}

#[derive(Debug, Clone, PartialEq)]
enum State {
    Idle,
    Collecting { credit: u32 },
    Dispensing { item: String, change: u32 },
    OutOfService(String),
}

#[derive(Debug)]
enum Action {
    Insert(Coin),
    Select(&'static str),
    Cancel,
    Service(bool),
}

#[derive(Debug, PartialEq)]
enum VendError {
    UnknownItem(String),
    SoldOut(String),
    InsufficientCredit { needed: u32, have: u32 },
    NotAccepting,
}

impl fmt::Display for VendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownItem(s) => write!(f, "no such item: {s}"),
            Self::SoldOut(s) => write!(f, "{s} is sold out"),
            Self::InsufficientCredit { needed, have } => write!(f, "insert {} more cents (have {have})", needed - have),
            Self::NotAccepting => f.write_str("machine is not accepting input"),
        }
    }
}

struct Machine {
    state: State,
    stock: BTreeMap<&'static str, (u32, u32)>,
    bank: u32,
}

impl Machine {
    fn step(&mut self, action: Action) -> Result<(), VendError> {
        let next = match (&self.state, action) {
            (State::OutOfService(_), Action::Service(false)) => State::Idle,
            (State::OutOfService(_), _) => return Err(VendError::NotAccepting),
            (_, Action::Service(true)) => State::OutOfService("maintenance".into()),
            (State::Idle | State::Dispensing { .. }, Action::Insert(c)) => State::Collecting { credit: c as u32 },
            (State::Collecting { credit }, Action::Insert(c)) => State::Collecting { credit: credit + c as u32 },
            (State::Collecting { credit }, Action::Cancel) => State::Dispensing { item: String::new(), change: *credit },
            (State::Collecting { credit }, Action::Select(name)) => {
                let credit = *credit;
                let (price, count) = self.stock.get_mut(name).ok_or_else(|| VendError::UnknownItem(name.to_string()))?;
                if *count == 0 {
                    return Err(VendError::SoldOut(name.to_string()));
                }
                if credit < *price {
                    return Err(VendError::InsufficientCredit { needed: *price, have: credit });
                }
                *count -= 1;
                self.bank += *price;
                State::Dispensing { item: name.to_string(), change: credit - *price }
            }
            (_, Action::Select(_) | Action::Cancel) => return Err(VendError::NotAccepting),
            (_, Action::Service(false)) => self.state.clone(),
        };
        self.state = next;
        Ok(())
    }
}

fn make_change(mut cents: u32) -> Vec<(Coin, u32)> {
    let mut out = vec![];
    for coin in [Coin::Dollar, Coin::Quarter, Coin::Dime, Coin::Nickel] {
        let n = cents / coin as u32;
        if n > 0 {
            out.push((coin, n));
            cents %= coin as u32;
        }
    }
    out
}

fn main() {
    let mut m = Machine { state: State::Idle, stock: BTreeMap::from([("chips", (125, 2)), ("soda", (150, 1)), ("gum", (35, 0))]), bank: 0 };
    use Action::*;
    use Coin::*;
    let script = vec![
        Select("chips"),
        Insert(Dollar),
        Select("chips"),
        Insert(Quarter),
        Insert(Dime),
        Select("chips"),
        Insert(Dollar),
        Insert(Dollar),
        Select("soda"),
        Insert(Quarter),
        Select("gum"),
        Select("candy"),
        Cancel,
        Service(true),
        Insert(Nickel),
        Service(false),
        Insert(Dollar),
        Insert(Quarter),
        Select("chips"),
        Insert(Dollar),
        Insert(Dollar),
        Select("chips"),
    ];
    for action in script {
        let desc = format!("{action:?}");
        match m.step(action) {
            Ok(()) => match &m.state {
                State::Dispensing { item, change } => {
                    let what = if item.is_empty() { "refund".to_string() } else { format!("vend {item}") };
                    println!("{desc:<16} -> {what}, change {change}c {:?}", make_change(*change));
                }
                s => println!("{desc:<16} -> {s:?}"),
            },
            Err(e) => println!("{desc:<16} !! {e}"),
        }
    }
    println!("bank {}c stock {:?}", m.bank, m.stock);
    println!("{:?} {} {}", Coin::Dime.max(Coin::Nickel), Coin::Quarter as u8, matches!(m.state, State::Collecting { credit } if credit > 100));
    let mut coins = vec![Quarter, Nickel, Dollar, Dime, Nickel];
    coins.sort();
    coins.dedup();
    println!("{coins:?}");
}
