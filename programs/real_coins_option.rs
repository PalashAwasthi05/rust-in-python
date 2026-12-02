#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum UsState {
    Alabama,
    Alaska,
    Delaware,
}

impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
            UsState::Delaware => year >= 1787,
        }
    }
}

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("Lucky penny!");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!");
            25
        }
    }
}

fn describe_state_quarter(coin: &Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };
    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn main() {
    let purse = vec![
        Coin::Penny,
        Coin::Quarter(UsState::Alaska),
        Coin::Dime,
        Coin::Quarter(UsState::Delaware),
        Coin::Nickel,
        Coin::Quarter(UsState::Alabama),
        Coin::Penny,
    ];
    let total: u32 = purse.iter().map(|c| value_in_cents(c) as u32).sum();
    println!("total = {} cents = ${}.{:02}", total, total / 100, total % 100);
    let mut count = 0;
    for coin in &purse {
        if let Coin::Quarter(state) = coin {
            println!("quarter: {state:?}");
        } else {
            count += 1;
        }
    }
    println!("non-quarters: {count}");
    for coin in &purse {
        if let Some(msg) = describe_state_quarter(coin) {
            println!("{msg}");
        }
    }
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    println!("{:?} {:?} {:?}", five, six, none);
    let config_max = Some(3u8);
    if let Some(max) = config_max {
        println!("The maximum is configured to be {max}");
    }
    let dice_roll = 9;
    let outcome = match dice_roll {
        3 => "add fancy hat",
        7 => "remove fancy hat",
        _ => "reroll",
    };
    println!("{outcome}");
    let mut states: Vec<UsState> = purse
        .iter()
        .filter_map(|c| match c {
            Coin::Quarter(s) => Some(*s),
            _ => None,
        })
        .collect();
    states.sort();
    println!("{:?}", states);
    let first_new = states.iter().find(|s| !s.existed_in(1900));
    println!("{:?}", first_new);
    let x: Option<u8> = Some(250);
    println!("{:?} {:?}", x.map(|v| v.checked_add(10)), x.and_then(|v| v.checked_add(5)));
    println!("{:?}", x.filter(|v| *v > 100).xor(None::<u8>));
    println!("{:?} {:?}", x.zip(Some('a')), x.or(Some(1)).ok_or("none"));
    let mut slot: Option<Coin> = None;
    let got = slot.get_or_insert_with(|| Coin::Dime);
    println!("{:?}", got);
    println!("{:?} {:?}", slot.take(), slot);
    let maybe_coin = slot.replace(Coin::Nickel);
    println!("{maybe_coin:?} {slot:?} {}", slot.as_ref().is_some_and(|c| matches!(c, Coin::Nickel)));
    let pennies = purse.iter().filter(|c| matches!(c, Coin::Penny)).count();
    println!("pennies: {pennies}");
    let opt_ref: Option<&Coin> = purse.last();
    println!("{:?}", opt_ref.map(value_in_cents).unwrap_or_default());
}
