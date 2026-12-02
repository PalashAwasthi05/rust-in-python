use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::io::{BufRead, BufReader, Cursor};

#[derive(Debug)]
enum CsvError { Unterminated(usize), Columns { line: usize, expected: usize, found: usize }, Field { line: usize, column: String, source: Box<dyn Error> } }

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CsvError::Unterminated(l) => write!(f, "line {l}: unterminated quote"),
            CsvError::Columns { line, expected, found } => write!(f, "line {line}: expected {expected} columns, found {found}"),
            CsvError::Field { line, column, source } => write!(f, "line {line}: column {column:?}: {source}"),
        }
    }
}

impl Error for CsvError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self { CsvError::Field { source, .. } => Some(source.as_ref()), _ => None }
    }
}

fn split_record(line: &str, n: usize) -> Result<Vec<String>, CsvError> {
    let mut fields = vec![];
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, quoted) {
            ('"', true) if chars.peek() == Some(&'"') => { cur.push('"'); chars.next(); }
            ('"', _) => quoted = !quoted,
            (',', false) => fields.push(std::mem::take(&mut cur)),
            (c, _) => cur.push(c),
        }
    }
    if quoted { return Err(CsvError::Unterminated(n)); }
    fields.push(cur);
    Ok(fields)
}

#[derive(Debug, Clone)]
struct Employee { name: String, dept: String, salary: u32, rating: f32 }

fn parse<R: BufRead>(r: R) -> (Vec<Employee>, Vec<CsvError>) {
    let mut lines = r.lines().enumerate();
    let header = split_record(&lines.next().unwrap().1.unwrap(), 1).unwrap();
    let col = |name: &str| header.iter().position(|h| h.trim() == name).unwrap();
    let (ni, di, si, ri) = (col("name"), col("dept"), col("salary"), col("rating"));
    let mut ok = vec![];
    let mut errs = vec![];
    for (i, line) in lines {
        let line = line.unwrap();
        if line.trim().is_empty() || line.starts_with('#') { continue; }
        let res = split_record(&line, i + 1).and_then(|f| {
            if f.len() != header.len() { return Err(CsvError::Columns { line: i + 1, expected: header.len(), found: f.len() }); }
            let salary = f[si].trim().parse::<u32>().map_err(|e| CsvError::Field { line: i + 1, column: "salary".into(), source: Box::new(e) })?;
            let rating = f[ri].trim().parse::<f32>().map_err(|e| CsvError::Field { line: i + 1, column: "rating".into(), source: e.into() })?;
            Ok(Employee { name: f[ni].clone(), dept: f[di].trim().to_string(), salary, rating })
        });
        match res { Ok(e) => ok.push(e), Err(e) => errs.push(e) }
    }
    (ok, errs)
}

const DATA: &str = "name,dept,salary,rating
\"Smith, Jane\",eng,120000,4.5
Bob \"The Builder\" Jones,ops,85000,3.9
\"Lee \"\"Ace\"\" Kim\",eng,135000,4.8
# comment line
Ana,sales,70000,4.1
Raj,sales,seventy,4.0
\"Unclosed,eng,1,1
Mia,ops,91000
Tom,eng,99000,x
Zoe,sales,64000,3.2

Ola,ops,88000,4.4";

fn main() {
    let (emps, errs) = parse(BufReader::new(Cursor::new(DATA)));
    for e in &errs {
        println!("error: {}", e);
        if let Some(src) = e.source() { println!("  caused by: {} / {:?}", src, src.to_string()); }
    }
    let mut by_dept: BTreeMap<&str, Vec<&Employee>> = BTreeMap::new();
    for e in &emps { by_dept.entry(&e.dept).or_default().push(e); }
    println!("{:<8}{:>4}{:>12}{:>12}{:>8}", "dept", "n", "total", "mean", "rating");
    for (d, list) in &by_dept {
        let total: u64 = list.iter().map(|e| e.salary as u64).sum();
        let rating = list.iter().map(|e| e.rating).sum::<f32>() / list.len() as f32;
        println!("{:<8}{:>4}{:>12}{:>12.2}{:>8.3}", d, list.len(), total, total as f64 / list.len() as f64, rating);
    }
    let mut ranked = emps.clone();
    ranked.sort_by(|a, b| b.rating.partial_cmp(&a.rating).unwrap().then_with(|| a.name.cmp(&b.name)));
    for (i, e) in ranked.iter().enumerate().take(3) { println!("#{} {:?} {} {:.1}", i + 1, e.name, e.dept, e.rating); }
    let median = { let mut s: Vec<u32> = emps.iter().map(|e| e.salary).collect(); s.sort(); if s.len() % 2 == 0 { (s[s.len() / 2 - 1] + s[s.len() / 2]) / 2 } else { s[s.len() / 2] } };
    println!("median salary {} of {}", median, emps.len());
    let out: Vec<String> = emps.iter().map(|e| {
        let name = if e.name.contains(',') || e.name.contains('"') { format!("\"{}\"", e.name.replace('"', "\"\"")) } else { e.name.clone() };
        format!("{},{},{}", name, e.dept, e.salary)
    }).collect();
    println!("{}", out.join("\n"));
    let boxed: Box<dyn Error + Send + Sync> = From::from("plain message");
    println!("{} / {:?}", boxed, boxed);
    let e2: Box<dyn Error> = Box::new(CsvError::Unterminated(3));
    println!("{:?} downcast {:?}", e2.to_string(), e2.downcast_ref::<CsvError>().map(|e| matches!(e, CsvError::Unterminated(3))));
}
