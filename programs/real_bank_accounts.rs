use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum TxError {
    InsufficientFunds { needed: u64, available: u64 },
    AccountNotFound(String),
    Frozen(String),
    InvalidAmount,
}

impl fmt::Display for TxError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TxError::InsufficientFunds { needed, available } => {
                write!(f, "insufficient funds: needed {} cents, have {}", needed, available)
            }
            TxError::AccountNotFound(id) => write!(f, "account {:?} not found", id),
            TxError::Frozen(id) => write!(f, "account {} is frozen", id),
            TxError::InvalidAmount => f.write_str("invalid amount"),
        }
    }
}

impl std::error::Error for TxError {}

trait Account {
    fn id(&self) -> &str;
    fn balance(&self) -> u64;
    fn deposit(&mut self, cents: u64) -> Result<u64, TxError>;
    fn withdraw(&mut self, cents: u64) -> Result<u64, TxError>;
    fn month_end(&mut self) -> Option<u64> {
        None
    }
    fn kind(&self) -> &'static str;
}

struct Checking {
    id: String,
    cents: u64,
    frozen: bool,
}

struct Savings {
    id: String,
    cents: u64,
    rate: f64,
}

impl Account for Checking {
    fn id(&self) -> &str { &self.id }
    fn balance(&self) -> u64 { self.cents }
    fn deposit(&mut self, cents: u64) -> Result<u64, TxError> {
        if self.frozen {
            return Err(TxError::Frozen(self.id.clone()));
        }
        if cents == 0 {
            return Err(TxError::InvalidAmount);
        }
        self.cents += cents;
        Ok(self.cents)
    }
    fn withdraw(&mut self, cents: u64) -> Result<u64, TxError> {
        if self.frozen {
            return Err(TxError::Frozen(self.id.clone()));
        }
        self.cents = self.cents.checked_sub(cents).ok_or(TxError::InsufficientFunds {
            needed: cents,
            available: self.cents,
        })?;
        Ok(self.cents)
    }
    fn kind(&self) -> &'static str { "checking" }
}

impl Account for Savings {
    fn id(&self) -> &str { &self.id }
    fn balance(&self) -> u64 { self.cents }
    fn deposit(&mut self, cents: u64) -> Result<u64, TxError> {
        if cents == 0 {
            Err(TxError::InvalidAmount)
        } else {
            self.cents += cents;
            Ok(self.cents)
        }
    }
    fn withdraw(&mut self, cents: u64) -> Result<u64, TxError> {
        if cents > self.cents {
            return Err(TxError::InsufficientFunds { needed: cents, available: self.cents });
        }
        self.cents -= cents;
        Ok(self.cents)
    }
    fn month_end(&mut self) -> Option<u64> {
        let interest = (self.cents as f64 * self.rate / 12.0).round() as u64;
        self.cents += interest;
        Some(interest)
    }
    fn kind(&self) -> &'static str { "savings" }
}

#[derive(Debug)]
enum Op<'a> {
    Deposit(&'a str, u64),
    Withdraw(&'a str, u64),
    Transfer { from: &'a str, to: &'a str, cents: u64 },
}

struct Bank {
    accounts: BTreeMap<String, Box<dyn Account>>,
    log: Vec<String>,
}

impl Bank {
    fn get(&mut self, id: &str) -> Result<&mut Box<dyn Account>, TxError> {
        self.accounts.get_mut(id).ok_or_else(|| TxError::AccountNotFound(id.to_string()))
    }

    fn apply(&mut self, op: &Op) -> Result<(), Box<dyn std::error::Error>> {
        match *op {
            Op::Deposit(id, c) => {
                let bal = self.get(id)?.deposit(c)?;
                self.log.push(format!("dep {id:<6} {:>8} -> {bal}", dollars(c)));
            }
            Op::Withdraw(id, c) => {
                let bal = self.get(id)?.withdraw(c)?;
                self.log.push(format!("wd  {id:<6} {:>8} -> {bal}", dollars(c)));
            }
            Op::Transfer { from, to, cents } => {
                self.get(to)?;
                self.get(from)?.withdraw(cents)?;
                self.get(to)?.deposit(cents)?;
                self.log.push(format!("xfer {from}->{to} {}", dollars(cents)));
            }
        }
        Ok(())
    }
}

fn dollars(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

fn main() {
    let mut bank = Bank { accounts: BTreeMap::new(), log: Vec::new() };
    bank.accounts.insert("alice".into(), Box::new(Checking { id: "alice".into(), cents: 10_000, frozen: false }));
    bank.accounts.insert("bob".into(), Box::new(Savings { id: "bob".into(), cents: 250_000, rate: 0.0425 }));
    bank.accounts.insert("carol".into(), Box::new(Checking { id: "carol".into(), cents: 500, frozen: true }));
    let ops = [
        Op::Deposit("alice", 2_550),
        Op::Withdraw("alice", 20_000),
        Op::Transfer { from: "bob", to: "alice", cents: 12_345 },
        Op::Deposit("dave", 100),
        Op::Withdraw("carol", 1),
        Op::Deposit("bob", 0),
        Op::Transfer { from: "alice", to: "zed", cents: 1 },
        Op::Withdraw("bob", 99),
    ];
    for op in &ops {
        match bank.apply(op) {
            Ok(()) => println!("ok   {:?}", op),
            Err(e) => println!("fail {:?}: {}", op, e),
        }
    }
    for month in 1..=3 {
        for (id, acct) in bank.accounts.iter_mut() {
            if let Some(interest) = acct.month_end() {
                println!("month {month}: {id} earned {} ({:.4}% of balance)", dollars(interest),
                         interest as f64 / acct.balance() as f64 * 100.0);
            }
        }
    }
    println!("--- log ---");
    for (i, line) in bank.log.iter().enumerate() {
        println!("{:03} {}", i + 1, line);
    }
    let total: u64 = bank.accounts.values().map(|a| a.balance()).sum();
    for a in bank.accounts.values() {
        println!("{:<8}{:>10}{:>12}", a.id(), a.kind(), dollars(a.balance()));
    }
    println!("total {} avg {:.3}", dollars(total), total as f64 / bank.accounts.len() as f64 / 100.0);
    let err: Box<dyn std::error::Error> = Box::new(TxError::InsufficientFunds { needed: 5, available: 2 });
    println!("{err} / {err:?}");
}
