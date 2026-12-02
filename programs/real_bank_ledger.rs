use std::cell::RefCell;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::rc::{Rc, Weak};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct AccountId(u32);

impl fmt::Display for AccountId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "ACC-{:04}", self.0) }
}

#[derive(Debug, PartialEq)]
enum BankError { Insufficient { id: AccountId, need: i64, have: i64 }, Frozen(AccountId), NoSuchAccount(u32), SameAccount }

impl fmt::Display for BankError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BankError::Insufficient { id, need, have } => write!(f, "{id}: insufficient funds (need {}, have {})", cents(*need), cents(*have)),
            BankError::Frozen(id) => write!(f, "{} is frozen", id),
            BankError::NoSuchAccount(n) => write!(f, "no account #{n}"),
            BankError::SameAccount => f.write_str("cannot transfer to same account"),
        }
    }
}
impl Error for BankError {}

fn cents(v: i64) -> String { format!("{}\x24{}.{:02}", if v < 0 { "-" } else { "" }, v.abs() / 100, v.abs() % 100) }

#[derive(Debug)]
struct Account { id: AccountId, owner: String, balance: i64, frozen: bool, history: Vec<(String, i64)>, bank: Weak<RefCell<Bank>> }

#[derive(Debug, Default)]
struct Bank { accounts: BTreeMap<AccountId, Rc<RefCell<Account>>>, next: u32, audit: Vec<String> }

fn open(bank: &Rc<RefCell<Bank>>, owner: &str, deposit: i64) -> Rc<RefCell<Account>> {
    let mut b = bank.borrow_mut();
    b.next += 1;
    let id = AccountId(b.next);
    let acc = Rc::new(RefCell::new(Account { id, owner: owner.into(), balance: deposit, frozen: false, history: vec![("open".into(), deposit)], bank: Rc::downgrade(bank) }));
    b.accounts.insert(id, Rc::clone(&acc));
    b.audit.push(format!("opened {id} for {owner}"));
    acc
}

fn lookup(bank: &RefCell<Bank>, n: u32) -> Result<Rc<RefCell<Account>>, BankError> {
    bank.borrow().accounts.get(&AccountId(n)).cloned().ok_or(BankError::NoSuchAccount(n))
}

fn transfer(bank: &RefCell<Bank>, from: u32, to: u32, amount: i64) -> Result<i64, Box<dyn Error>> {
    if from == to { return Err(Box::new(BankError::SameAccount)); }
    if amount <= 0 { return Err(format!("invalid amount {}", amount).into()); }
    let src = lookup(bank, from)?;
    let dst = lookup(bank, to)?;
    {
        let s = src.borrow();
        if s.frozen { return Err(BankError::Frozen(s.id).into()); }
        if s.balance < amount { return Err(Box::new(BankError::Insufficient { id: s.id, need: amount, have: s.balance })); }
    }
    let mut s = src.borrow_mut();
    let mut d = dst.borrow_mut();
    s.balance -= amount;
    d.balance += amount;
    s.history.push((format!("to {}", d.id), -amount));
    d.history.push((format!("from {}", s.id), amount));
    bank.borrow_mut().audit.push(format!("{} -> {}: {}", s.id, d.id, cents(amount)));
    Ok(s.balance)
}

fn main() {
    let bank = Rc::new(RefCell::new(Bank::default()));
    let alice = open(&bank, "Alice", 100_00);
    let bob = open(&bank, "Bob", 25_50);
    let _carol = open(&bank, "Carol", 0);
    println!("rc counts: alice={} weak={}", Rc::strong_count(&alice), Rc::weak_count(&bank));
    let ops = [(1, 2, 30_25), (2, 3, 60_00), (2, 3, 55_75), (3, 3, 1), (1, 9, 5), (1, 2, -4), (3, 1, 10_00)];
    for (from, to, amt) in ops {
        match transfer(&bank, from, to, amt) {
            Ok(left) => println!("ok   {from}->{to} {:>8} left {}", cents(amt), cents(left)),
            Err(e) => println!("fail {from}->{to} {:>8} {}", cents(amt), e),
        }
    }
    bob.borrow_mut().frozen = true;
    if let Err(e) = transfer(&bank, 2, 1, 1_00) {
        println!("{e}");
        match e.downcast_ref::<BankError>() { Some(be) => println!("downcast: {:?}", be), None => println!("not a bank error") }
    }
    let e = transfer(&bank, 1, 2, 0).unwrap_err();
    println!("{} / is BankError: {}", e, e.is::<BankError>());
    for (id, acc) in bank.borrow().accounts.iter() {
        let a = acc.borrow();
        let total: i64 = a.history.iter().map(|(_, v)| v).sum();
        println!("{id} {:<6} {:>10} frozen={:<5} entries={} check={}", a.owner, cents(a.balance), a.frozen, a.history.len(), total == a.balance);
    }
    let total: i64 = bank.borrow().accounts.values().map(|a| a.borrow().balance).sum();
    println!("total {}", cents(total));
    for line in &bank.borrow().audit { println!("audit: {line}"); }
    let back = alice.borrow().bank.upgrade().map(|b| b.borrow().accounts.len());
    println!("via weak: {:?}", back);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let _a = alice.borrow_mut(); let _b = alice.borrow(); }));
    println!("double borrow panicked: {}", r.is_err());
    drop(alice);
    println!("cents(-5) = {}", cents(-5));
}
