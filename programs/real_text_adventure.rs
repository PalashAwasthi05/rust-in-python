use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Room { Hall, Library, Vault, Garden, Exit }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum ItemKind { Key, Lamp, Book, Coin }

#[derive(Debug)]
enum Command {
    Go(String),
    Take(String),
    Drop(String),
    Look,
    Inventory,
    Use(String),
    Quit,
    Unknown(String),
}

impl fmt::Display for Room {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Room::Hall => "the great hall",
            Room::Library => "a dusty library",
            Room::Vault => "the vault",
            Room::Garden => "an overgrown garden",
            Room::Exit => "the outside world",
        };
        f.pad(s)
    }
}

fn parse(line: &str) -> Command {
    let mut parts = line.split_whitespace();
    let verb = parts.next().unwrap_or("").to_ascii_lowercase();
    let rest: Vec<&str> = parts.collect();
    let arg = rest.join(" ");
    match verb.as_str() {
        "go" | "walk" => Command::Go(arg),
        "take" | "get" => Command::Take(arg),
        "drop" => Command::Drop(arg),
        "look" | "l" => Command::Look,
        "inv" | "i" => Command::Inventory,
        "use" => Command::Use(arg),
        "quit" => Command::Quit,
        _ => Command::Unknown(line.trim().to_string()),
    }
}

fn item_from(name: &str) -> Option<ItemKind> {
    match name {
        "key" => Some(ItemKind::Key),
        "lamp" => Some(ItemKind::Lamp),
        "book" => Some(ItemKind::Book),
        "coin" => Some(ItemKind::Coin),
        _ => None,
    }
}

struct Game {
    room: Room,
    inventory: Vec<ItemKind>,
    floor: HashMap<Room, Vec<ItemKind>>,
    vault_open: bool,
    moves: u32,
}

impl Game {
    fn exits(&self) -> Vec<(&'static str, Room)> {
        match self.room {
            Room::Hall => vec![("north", Room::Library), ("east", Room::Garden), ("down", Room::Vault)],
            Room::Library => vec![("south", Room::Hall)],
            Room::Garden => vec![("west", Room::Hall), ("gate", Room::Exit)],
            Room::Vault => vec![("up", Room::Hall)],
            Room::Exit => vec![],
        }
    }

    fn step(&mut self, cmd: Command) -> Result<bool, String> {
        self.moves += 1;
        match cmd {
            Command::Go(dir) => {
                let (_, target) = *self.exits().iter().find(|(d, _)| *d == dir)
                    .ok_or_else(|| format!("you can't go {:?}", dir))?;
                if target == Room::Vault && !self.vault_open {
                    return Err("the vault door is locked".into());
                }
                if target == Room::Exit && !self.inventory.contains(&ItemKind::Coin) {
                    return Err("the gatekeeper wants a coin".into());
                }
                self.room = target;
                println!("You enter {}.", self.room);
                Ok(target == Room::Exit)
            }
            Command::Take(name) => {
                let kind = item_from(&name).ok_or(format!("what is a {name}?"))?;
                let here = self.floor.entry(self.room).or_default();
                let pos = here.iter().position(|k| *k == kind).ok_or(format!("no {} here", name))?;
                self.inventory.push(here.remove(pos));
                println!("Taken: {:?}", kind);
                Ok(false)
            }
            Command::Drop(name) => {
                let kind = item_from(&name).ok_or("unknown item")?;
                let pos = self.inventory.iter().position(|k| *k == kind).ok_or("you don't have that")?;
                let k = self.inventory.swap_remove(pos);
                self.floor.entry(self.room).or_default().push(k);
                println!("Dropped {k:?}");
                Ok(false)
            }
            Command::Look => {
                let items = self.floor.get(&self.room).map(|v| v.as_slice()).unwrap_or(&[]);
                let exits: Vec<_> = self.exits().into_iter().map(|(d, _)| d).collect();
                println!("[{:^24}] items={:?} exits={}", self.room, items, exits.join("/"));
                Ok(false)
            }
            Command::Inventory => {
                let mut inv = self.inventory.clone();
                inv.sort();
                println!("You carry: {:?}", inv);
                Ok(false)
            }
            Command::Use(name) => match (item_from(&name), self.room) {
                (Some(ItemKind::Key), Room::Hall) if self.inventory.contains(&ItemKind::Key) => {
                    self.vault_open = true;
                    println!("Click. The vault is open.");
                    Ok(false)
                }
                (Some(ItemKind::Book), _) => {
                    println!("The book reads: 'the key is under the lamp'");
                    Ok(false)
                }
                (Some(k), r) => Err(format!("using {:?} in {} does nothing", k, r)),
                (None, _) => Err(format!("cannot use {name:?}")),
            },
            Command::Quit => Ok(true),
            Command::Unknown(s) => Err(format!("I don't understand '{}'", s)),
        }
    }
}

const SCRIPT: &str = "look
go north
take book
use book
take lamp
go south
GET key
go east
take key
inv
go west
use key
go down
look
take coin
drop lamp
look
go up
go east
dance wildly
go gate
";

fn main() {
    let mut floor = HashMap::new();
    floor.insert(Room::Library, vec![ItemKind::Book, ItemKind::Lamp]);
    floor.insert(Room::Garden, vec![ItemKind::Key]);
    floor.insert(Room::Vault, vec![ItemKind::Coin]);
    let mut game = Game { room: Room::Hall, inventory: vec![], floor, vault_open: false, moves: 0 };
    for (n, line) in SCRIPT.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        print!("{:>2}> {:<14}", n + 1, line);
        let cmd = parse(line);
        match game.step(cmd) {
            Ok(true) => {
                println!("*** finished in {} moves ***", game.moves);
                break;
            }
            Ok(false) => {}
            Err(e) => println!("!! {}", e),
        }
    }
    println!("final room: {:?}, carrying {}", game.room, game.inventory.len());
}
