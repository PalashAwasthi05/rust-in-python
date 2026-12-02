use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug, Default)]
struct Account {
    id: u32,
    balance: i64,
    history: Vec<i64>,
}

struct Bank {
    accounts: HashMap<u32, Rc<RefCell<Account>>>,
}

impl Bank {
    fn new() -> Self {
        Bank { accounts: HashMap::new() }
    }

    fn open(&mut self, id: u32, initial: i64) -> Rc<RefCell<Account>> {
        let acct = Rc::new(RefCell::new(Account { id, balance: initial, history: vec![initial] }));
        self.accounts.insert(id, Rc::clone(&acct));
        acct
    }

    fn transfer(&self, from: u32, to: u32, amount: i64) -> Result<(), String> {
        let src = self.accounts.get(&from).ok_or(format!("no account {from}"))?;
        let dst = self.accounts.get(&to).ok_or(format!("no account {to}"))?;
        let mut s = src.borrow_mut();
        if s.balance < amount {
            return Err(format!("insufficient funds in {}: {} < {}", s.id, s.balance, amount));
        }
        let mut d = dst.borrow_mut();
        s.balance -= amount;
        s.history.push(-amount);
        d.balance += amount;
        d.history.push(amount);
        Ok(())
    }

    fn report(&self) {
        let mut ids: Vec<_> = self.accounts.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let a = self.accounts[&id].borrow();
            println!("  #{} balance {:>5} history {:?}", a.id, a.balance, a.history);
        }
    }
}

fn main() {
    let mut bank = Bank::new();
    let alice = bank.open(1, 100);
    bank.open(2, 50);
    bank.open(3, 0);
    for (from, to, amt) in [(1, 2, 30), (2, 3, 70), (3, 1, 100), (4, 1, 5), (2, 9, 1)] {
        match bank.transfer(from, to, amt) {
            Ok(()) => println!("transfer {from}->{to} {amt}: ok"),
            Err(e) => println!("transfer {from}->{to} {amt}: {e}"),
        }
    }
    bank.report();
    alice.borrow_mut().balance += 1;
    println!("alice now {}", alice.borrow().balance);
    println!("strong refs to alice: {}", Rc::strong_count(&alice));
    let r = bank.transfer(1, 1, 10);
    println!("self transfer: {:?}", r);
}
