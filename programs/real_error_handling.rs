use std::fmt;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::num::ParseIntError;
use std::path::PathBuf;

#[derive(Debug)]
enum ConfigError {
    Io(io::Error),
    Parse { line: usize, source: ParseIntError },
    Missing(&'static str),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "io error: {e}"),
            ConfigError::Parse { line, source } => write!(f, "line {line}: {source}"),
            ConfigError::Missing(key) => write!(f, "missing key {key}"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::Io(e) => Some(e),
            ConfigError::Parse { source, .. } => Some(source),
            ConfigError::Missing(_) => None,
        }
    }
}

impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self {
        ConfigError::Io(e)
    }
}

#[derive(Debug, Default)]
struct Config {
    port: u16,
    workers: u32,
}

fn parse_config(text: &str) -> Result<Config, ConfigError> {
    let mut port = None;
    let mut workers = None;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        match key.trim() {
            "port" => port = Some(value.trim().parse::<u16>().map_err(|e| ConfigError::Parse { line: i + 1, source: e })?),
            "workers" => workers = Some(value.trim().parse().map_err(|source| ConfigError::Parse { line: i + 1, source })?),
            _ => {}
        }
    }
    Ok(Config { port: port.ok_or(ConfigError::Missing("port"))?, workers: workers.unwrap_or(4) })
}

fn load(path: &PathBuf) -> Result<Config, ConfigError> {
    let mut s = String::new();
    File::open(path)?.read_to_string(&mut s)?;
    parse_config(&s)
}

fn read_or_create(path: &PathBuf) -> io::Result<String> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let mut f = File::create(path)?;
            f.write_all(b"port = 8080\n")?;
            Ok(String::from("created"))
        }
        Err(e) => Err(e),
    }
}

fn report(r: &Result<Config, ConfigError>) {
    match r {
        Ok(c) => println!("ok {:?}", c),
        Err(e) => {
            println!("error: {e}");
            let mut cur: Option<&dyn std::error::Error> = std::error::Error::source(e);
            while let Some(s) = cur {
                println!("  caused by: {s}");
                cur = s.source();
            }
        }
    }
}

fn main() {
    let dir = std::env::temp_dir().join(format!("real_error_handling_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("app.conf");
    report(&load(&path));
    println!("{:?}", read_or_create(&path).unwrap());
    println!("{:?}", read_or_create(&path).unwrap());
    report(&load(&path));
    for text in ["port=80\nworkers=x", "# nothing\nworkers = 2", "port = 70000", "port=1\n\nworkers=-3", "port = 22\nworkers= 16 "] {
        report(&parse_config(text));
    }
    let e = parse_config("port=abc").unwrap_err();
    println!("{e:?}");
    let empty: Result<u8, _> = "".parse::<u8>();
    println!("{:?}", empty);
    let r: Result<Vec<i32>, _> = "1,2,x,4".split(',').map(str::parse::<i32>).collect();
    println!("{:?}", r);
    let sum: Result<i32, ParseIntError> = "1,2,3".split(',').map(|s| s.parse::<i32>()).sum();
    println!("{:?}", sum);
    let (oks, errs): (Vec<_>, Vec<_>) = ["7", "eight", "9"].iter().map(|s| s.parse::<u8>()).partition(|r| r.is_ok());
    println!("{:?} {:?}", oks.into_iter().map(Result::unwrap).collect::<Vec<_>>(), errs.len());
    let missing = File::open(dir.join("nope.txt"));
    match missing {
        Err(ref e) => println!("{} / {:?}", e, e.kind()),
        Ok(_) => println!("??"),
    }
    fs::remove_dir_all(&dir).unwrap();
    println!("cleaned: {}", !dir.exists());
}
