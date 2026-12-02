use std::error::Error;
use std::fmt;

#[derive(Debug)]
enum AppError {
    NotFound { key: String },
    Invalid(std::num::ParseFloatError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::NotFound { key } => write!(f, "key {key:?} not found"),
            AppError::Invalid(_) => write!(f, "invalid number"),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Invalid(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::num::ParseFloatError> for AppError {
    fn from(e: std::num::ParseFloatError) -> Self {
        AppError::Invalid(e)
    }
}

fn lookup<'a>(table: &'a [(&'a str, &'a str)], key: &str) -> Result<&'a str, AppError> {
    table
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .ok_or_else(|| AppError::NotFound { key: key.to_string() })
}

fn price(table: &[(&str, &str)], key: &str) -> Result<f64, AppError> {
    Ok(lookup(table, key)?.trim().parse::<f64>()?)
}

fn total(table: &[(&str, &str)], keys: &[&str]) -> Result<f64, Box<dyn Error>> {
    let mut sum = 0.0;
    for key in keys {
        let p = price(table, key)?;
        if p < 0.0 {
            return Err(format!("negative price for {key}: {p}").into());
        }
        sum += p;
    }
    Ok(sum)
}

fn chain(e: &dyn Error) -> String {
    let mut parts = vec![e.to_string()];
    let mut cur = e.source();
    while let Some(s) = cur {
        parts.push(s.to_string());
        cur = s.source();
    }
    parts.join(": ")
}

fn main() -> Result<(), Box<dyn Error>> {
    let table = [("apple", "1.25"), ("pear", " 0.5 "), ("melon", "3,10"), ("refund", "-2")];
    for keys in [&["apple", "pear"][..], &["apple", "kiwi"], &["melon"], &["refund"], &[]] {
        match total(&table, keys) {
            Ok(t) => println!("{keys:?} -> {t:.2}"),
            Err(e) => println!("{keys:?} -> error: {}", chain(e.as_ref())),
        }
    }
    let e: Box<dyn Error> = Box::new(AppError::NotFound { key: "x".into() });
    match e.downcast::<AppError>() {
        Ok(app) => println!("downcast ok: {app:?}"),
        Err(other) => println!("not an AppError: {other}"),
    }
    let bad: Box<dyn Error + Send + Sync> = "plain".into();
    println!("{:?}", bad.downcast_ref::<AppError>().is_none());
    println!("about to fail");
    let t = total(&table, &["apple", "melon"])?;
    println!("never printed {t}");
    Ok(())
}
