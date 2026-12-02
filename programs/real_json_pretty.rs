use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(BTreeMap<String, Json>) }

struct P<'a> { it: Peekable<Chars<'a>>, pos: usize }

impl<'a> P<'a> {
    fn ws(&mut self) { while matches!(self.it.peek(), Some(c) if c.is_whitespace()) { self.bump(); } }
    fn bump(&mut self) -> Option<char> { self.pos += 1; self.it.next() }
    fn expect(&mut self, c: char) -> Result<(), String> {
        match self.bump() { Some(x) if x == c => Ok(()), other => Err(format!("expected {:?} at {}, got {:?}", c, self.pos, other)) }
    }
    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        match self.it.peek().copied() {
            Some('n') => { for c in "null".chars() { self.expect(c)?; } Ok(Json::Null) }
            Some('t') => { for c in "true".chars() { self.expect(c)?; } Ok(Json::Bool(true)) }
            Some('f') => { for c in "false".chars() { self.expect(c)?; } Ok(Json::Bool(false)) }
            Some('"') => self.string().map(Json::Str),
            Some('[') => {
                self.bump();
                let mut v = vec![];
                self.ws();
                if self.it.peek() == Some(&']') { self.bump(); return Ok(Json::Arr(v)); }
                loop {
                    v.push(self.value()?);
                    self.ws();
                    match self.bump() { Some(',') => continue, Some(']') => return Ok(Json::Arr(v)), o => return Err(format!("bad array sep {:?}", o)) }
                }
            }
            Some('{') => {
                self.bump();
                let mut m = BTreeMap::new();
                self.ws();
                if self.it.peek() == Some(&'}') { self.bump(); return Ok(Json::Obj(m)); }
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    self.expect(':')?;
                    let v = self.value()?;
                    m.insert(k, v);
                    self.ws();
                    match self.bump() { Some(',') => {}, Some('}') => return Ok(Json::Obj(m)), o => return Err(format!("bad object sep {:?} at {}", o, self.pos)) }
                }
            }
            Some(c) if c == '-' || c.is_ascii_digit() => {
                let mut s = String::new();
                while let Some(&c) = self.it.peek() {
                    if c.is_ascii_digit() || "+-.eE".contains(c) { s.push(c); self.bump(); } else { break; }
                }
                s.parse().map(Json::Num).map_err(|e| format!("{e}: {s:?}"))
            }
            other => Err(format!("unexpected {:?} at {}", other, self.pos)),
        }
    }
    fn string(&mut self) -> Result<String, String> {
        self.expect('"')?;
        let mut s = String::new();
        loop {
            match self.bump().ok_or("unterminated string")? {
                '"' => return Ok(s),
                '\\' => match self.bump().ok_or("bad escape")? {
                    'n' => s.push('\n'), 't' => s.push('\t'), '"' => s.push('"'), '\\' => s.push('\\'), '/' => s.push('/'),
                    'u' => {
                        let hex: String = (0..4).filter_map(|_| self.bump()).collect();
                        let code = u32::from_str_radix(&hex, 16).map_err(|e| e.to_string())?;
                        s.push(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER));
                    }
                    c => return Err(format!("unknown escape \\{c}")),
                },
                c => s.push(c),
            }
        }
    }
}

impl fmt::Display for Json {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let indent = f.width().unwrap_or(0);
        let pretty = f.alternate();
        let pad = |n: usize| if pretty { format!("\n{}", " ".repeat(n)) } else { String::new() };
        match self {
            Json::Null => f.write_str("null"),
            Json::Bool(b) => write!(f, "{}", b),
            Json::Num(n) if n.fract() == 0.0 && n.abs() < 1e15 => write!(f, "{}", *n as i64),
            Json::Num(n) => write!(f, "{}", n),
            Json::Str(s) => write!(f, "{:?}", s),
            Json::Arr(v) if v.is_empty() => f.write_str("[]"),
            Json::Arr(v) => {
                f.write_char('[')?;
                for (i, x) in v.iter().enumerate() {
                    if i > 0 { f.write_char(',')?; }
                    f.write_str(&pad(indent + 2))?;
                    if pretty { write!(f, "{:#w$}", x, w = indent + 2)?; } else { write!(f, "{}", x)?; }
                }
                write!(f, "{}]", pad(indent))
            }
            Json::Obj(m) if m.is_empty() => f.write_str("{}"),
            Json::Obj(m) => {
                f.write_char('{')?;
                for (i, (k, x)) in m.iter().enumerate() {
                    if i > 0 { f.write_char(',')?; }
                    f.write_str(&pad(indent + 2))?;
                    write!(f, "{:?}:{}", k, if pretty { " " } else { "" })?;
                    if pretty { write!(f, "{:#w$}", x, w = indent + 2)?; } else { write!(f, "{}", x)?; }
                }
                write!(f, "{}}}", pad(indent))
            }
        }
    }
}

fn depth(j: &Json) -> usize {
    match j { Json::Arr(v) => 1 + v.iter().map(depth).max().unwrap_or(0), Json::Obj(m) => 1 + m.values().map(depth).max().unwrap_or(0), _ => 0 }
}

fn main() {
    let src = r#"{"name": "rust-in-python", "version": 1.5, "tags": ["interp", "python", "\u00e9t\u00e9"],
        "deps": {}, "stats": {"lines": 20000, "ratio": -0.25, "big": 1e300, "ok": true, "none": null},
        "nested": [[1, [2, [3, []]]], {"k": "tab\there \"q\""}]}"#;
    let mut p = P { it: src.chars().peekable(), pos: 0 };
    let doc = p.value().unwrap();
    println!("{}", doc);
    println!("{:#}", doc);
    println!("depth {}", depth(&doc));
    if let Json::Obj(m) = &doc {
        println!("keys {:?}", m.keys().collect::<Vec<_>>());
        println!("{:?}", m.get("tags"));
    }
    for bad in ["[1, 2", "{\"a\" 1}", "tru", "\"abc", "[1,]", "{\"x\": \"\\q\"}", "-", "\"\\u12G4\""] {
        let mut p = P { it: bad.chars().peekable(), pos: 0 };
        println!("{:<14} => {:?}", bad, p.value());
    }
    let built = Json::Arr(vec![Json::Num(1.0), Json::Num(2.5), Json::Str("x\ny".into()), Json::Obj(BTreeMap::from([("z".to_string(), Json::Null)]))]);
    let mut s = String::new();
    write!(s, "{built}").unwrap();
    println!("{s} {}", s.len());
    println!("{}", built == built.clone());
}
