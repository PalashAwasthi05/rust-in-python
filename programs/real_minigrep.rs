use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Config {
    pub query: String,
    pub file_path: PathBuf,
    pub ignore_case: bool,
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>, ignore_case: bool) -> Result<Config, &'static str> {
        args.next();
        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };
        let file_path = match args.next() {
            Some(arg) => PathBuf::from(arg),
            None => return Err("Didn't get a file path"),
        };
        Ok(Config { query, file_path, ignore_case })
    }
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents.lines().filter(|line| line.contains(query)).collect()
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut results = Vec::new();
    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }
    results
}

pub fn run(config: &Config) -> Result<usize, Box<dyn Error>> {
    let contents = fs::read_to_string(&config.file_path)?;
    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };
    for line in &results {
        println!("{line}");
    }
    Ok(results.len())
}

fn args(list: &[&str]) -> impl Iterator<Item = String> {
    list.iter().map(|s| s.to_string()).collect::<Vec<_>>().into_iter()
}

fn main() {
    let dir = std::env::temp_dir();
    let poem = dir.join(format!("real_minigrep_{}.txt", std::process::id()));
    fs::write(
        &poem,
        "I'm nobody! Who are you?\nAre you nobody, too?\nThen there's a pair of us - don't tell!\nThey'd banish us, you know.\n\nHow dreary to be somebody!\nHow public, like a frog\nTo tell your name the livelong day\nTo an admiring bog!\n",
    )
    .unwrap();
    let poem_str = poem.to_str().unwrap();
    let missing = dir.join("real_minigrep_definitely_missing.txt");
    let cases: Vec<(Vec<&str>, bool)> = vec![
        (vec!["minigrep", "to", poem_str], false),
        (vec!["minigrep", "to", poem_str], true),
        (vec!["minigrep", "body", poem_str], false),
        (vec!["minigrep", "FROG", poem_str], true),
        (vec!["minigrep", "zebra", poem_str], true),
        (vec!["minigrep"], false),
        (vec!["minigrep", "x"], false),
        (vec!["minigrep", "x", missing.to_str().unwrap()], false),
    ];
    for (argv, ignore_case) in cases {
        println!("--- {:?} ignore_case={ignore_case}", argv.get(1));
        let config = match Config::build(args(&argv), ignore_case) {
            Ok(c) => c,
            Err(err) => {
                println!("Problem parsing arguments: {err}");
                continue;
            }
        };
        match run(&config) {
            Ok(n) => println!("({n} matches in {:?})", Path::new(&config.file_path).file_name().map(|n| n.len() > 0)),
            Err(e) => println!("Application error: {e}"),
        }
    }
    let contents = "Rust:\nsafe, fast, productive.\nPick three.\nTrust me.";
    assert_eq!(vec!["safe, fast, productive."], search("duct", contents));
    assert_eq!(vec!["Rust:", "Trust me."], search_case_insensitive("rUsT", contents));
    fs::remove_file(&poem).unwrap();
    println!("exists after cleanup: {}", poem.exists());
}
