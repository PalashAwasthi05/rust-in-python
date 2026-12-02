use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::{self, BufRead, BufWriter, Cursor, Write};
use std::path::PathBuf;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum Cmd {
    Set(String, String),
    Get(String),
    Del(String),
    Incr(String, i64),
    Keys(Option<String>),
    Save,
    Load,
    Begin,
    Rollback,
}

#[derive(Debug)]
enum ParseError { Empty, UnknownVerb(String), Arity { verb: &'static str, want: usize, got: usize }, BadNumber(std::num::ParseIntError) }

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty command"),
            ParseError::UnknownVerb(v) => write!(f, "unknown verb '{}'", v),
            ParseError::Arity { verb, want, got } => write!(f, "{verb} takes {want} args, got {got}"),
            ParseError::BadNumber(e) => write!(f, "bad number: {e}"),
        }
    }
}

impl From<std::num::ParseIntError> for ParseError {
    fn from(e: std::num::ParseIntError) -> Self { ParseError::BadNumber(e) }
}

impl FromStr for Cmd {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        let (verb, args) = parts.split_first().ok_or(ParseError::Empty)?;
        let need = |verb: &'static str, n: usize| -> Result<(), ParseError> {
            if args.len() == n { Ok(()) } else { Err(ParseError::Arity { verb, want: n, got: args.len() }) }
        };
        Ok(match verb.to_uppercase().as_str() {
            "SET" => { need("SET", 2)?; Cmd::Set(args[0].into(), args[1].into()) }
            "GET" => { need("GET", 1)?; Cmd::Get(args[0].into()) }
            "DEL" => { need("DEL", 1)?; Cmd::Del(args[0].into()) }
            "INCR" => {
                let by = if args.len() == 2 { args[1].parse()? } else { need("INCR", 1)?; 1 };
                Cmd::Incr(args[0].into(), by)
            }
            "KEYS" => Cmd::Keys(args.first().map(|s| s.to_string())),
            "SAVE" => Cmd::Save,
            "LOAD" => Cmd::Load,
            "BEGIN" => Cmd::Begin,
            "ROLLBACK" => Cmd::Rollback,
            other => return Err(ParseError::UnknownVerb(other.to_lowercase())),
        })
    }
}

struct Store { data: BTreeMap<String, String>, snapshots: Vec<BTreeMap<String, String>>, path: PathBuf }

impl Store {
    fn exec(&mut self, cmd: Cmd) -> io::Result<String> {
        Ok(match cmd {
            Cmd::Set(k, v) => match self.data.insert(k, v) { Some(old) => format!("OK (was {old:?})"), None => "OK".into() },
            Cmd::Get(k) => self.data.get(&k).map_or_else(|| "(nil)".to_string(), |v| format!("{v:?}")),
            Cmd::Del(k) => format!("(integer) {}", self.data.remove(&k).is_some() as u8),
            Cmd::Incr(k, by) => {
                let cur = self.data.get(&k).map(|v| v.parse::<i64>()).transpose();
                match cur {
                    Ok(n) => {
                        let n = n.unwrap_or(0).checked_add(by).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "overflow"))?;
                        self.data.insert(k, n.to_string());
                        format!("(integer) {n}")
                    }
                    Err(e) => format!("ERR value is not an integer: {}", e),
                }
            }
            Cmd::Keys(prefix) => {
                let keys: Vec<&str> = self.data.keys().map(String::as_str).filter(|k| prefix.as_deref().map_or(true, |p| k.starts_with(p))).collect();
                format!("{:?}", keys)
            }
            Cmd::Save => {
                let mut w = BufWriter::new(fs::File::create(&self.path)?);
                for (k, v) in &self.data { writeln!(w, "{}\t{}", k, v)?; }
                w.flush()?;
                format!("saved {} keys ({} bytes)", self.data.len(), fs::metadata(&self.path)?.len())
            }
            Cmd::Load => {
                let text = fs::read_to_string(&self.path)?;
                self.data = text.lines().filter_map(|l| l.split_once('\t')).map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
                format!("loaded {} keys", self.data.len())
            }
            Cmd::Begin => { self.snapshots.push(self.data.clone()); format!("depth {}", self.snapshots.len()) }
            Cmd::Rollback => match self.snapshots.pop() {
                Some(s) => { self.data = s; "rolled back".into() }
                None => "ERR no transaction".into(),
            },
        })
    }
}

const SCRIPT: &str = "SET name alice
SET count 10
get name
INCR count
INCR count -15
INCR name
INCR fresh
INCR big 9223372036854775807
INCR big
SET name bob
KEYS
keys c
BEGIN
DEL count
DEL count
SET temp x
KEYS
ROLLBACK
ROLLBACK
SAVE
DEL name
SET extra 1
LOAD
KEYS
FLY away
SET onlyone
INCR count abc

";

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!("real_kv_store_{}.db", std::process::id()));
    let mut store = Store { data: BTreeMap::new(), snapshots: vec![], path: path.clone() };
    let input = Cursor::new(SCRIPT);
    for (i, line) in input.lines().enumerate() {
        let line = line?;
        let reply = match line.parse::<Cmd>() {
            Ok(cmd) => match store.exec(cmd) { Ok(r) => r, Err(e) => format!("IOERR {} ({:?})", e, e.kind()) },
            Err(e) => format!("ERR {}", e),
        };
        println!("{:>2} {:<32} => {}", i + 1, line, reply);
    }
    println!("{:?}", "SET a b".parse::<Cmd>());
    fs::remove_file(&path)?;
    println!("file removed: {}", !path.exists());
    Ok(())
}
