use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::iter::Peekable;

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(BTreeMap<String, Value>),
}

#[derive(Debug, Clone, PartialEq)]
enum Tok { LBrace, RBrace, LBrack, RBrack, Colon, Comma, Str(String), Num(f64), True, False, Null }

#[derive(Debug, PartialEq)]
enum JsonError { UnexpectedChar(char, usize), UnexpectedEnd, UnexpectedToken(Tok), BadEscape(char), BadNumber(String) }

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsonError::UnexpectedChar(c, at) => write!(f, "unexpected {:?} at {}", c, at),
            JsonError::UnexpectedEnd => f.write_str("unexpected end"),
            JsonError::UnexpectedToken(t) => write!(f, "unexpected token {:?}", t),
            JsonError::BadEscape(c) => write!(f, "bad escape \\{}", c),
            JsonError::BadNumber(s) => write!(f, "bad number {s}"),
        }
    }
}

impl std::error::Error for JsonError {}

fn lex(src: &str) -> Result<Vec<Tok>, JsonError> {
    let mut out = Vec::new();
    let mut it = src.char_indices().peekable();
    while let Some(&(i, c)) = it.peek() {
        match c {
            ' ' | '\n' | '\t' | '\r' => { it.next(); }
            '{' => { it.next(); out.push(Tok::LBrace); }
            '}' => { it.next(); out.push(Tok::RBrace); }
            '[' => { it.next(); out.push(Tok::LBrack); }
            ']' => { it.next(); out.push(Tok::RBrack); }
            ':' => { it.next(); out.push(Tok::Colon); }
            ',' => { it.next(); out.push(Tok::Comma); }
            '"' => {
                it.next();
                let mut s = String::new();
                loop {
                    match it.next() {
                        None => return Err(JsonError::UnexpectedEnd),
                        Some((_, '"')) => break,
                        Some((_, '\\')) => match it.next().map(|p| p.1) {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some('"') => s.push('"'),
                            Some('\\') => s.push('\\'),
                            Some('u') => {
                                let hex: String = (0..4).filter_map(|_| it.next().map(|p| p.1)).collect();
                                let code = u32::from_str_radix(&hex, 16).map_err(|_| JsonError::BadEscape('u'))?;
                                s.push(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER));
                            }
                            Some(other) => return Err(JsonError::BadEscape(other)),
                            None => return Err(JsonError::UnexpectedEnd),
                        },
                        Some((_, ch)) => s.push(ch),
                    }
                }
                out.push(Tok::Str(s));
            }
            '-' | '0'..='9' => {
                let mut s = String::new();
                while let Some(&(_, d)) = it.peek() {
                    if d.is_ascii_digit() || "+-.eE".contains(d) { s.push(d); it.next(); } else { break; }
                }
                out.push(Tok::Num(s.parse().map_err(|_| JsonError::BadNumber(s.clone()))?));
            }
            c if c.is_ascii_alphabetic() => {
                let mut w = String::new();
                while let Some(&(_, d)) = it.peek() {
                    if d.is_ascii_alphabetic() { w.push(d); it.next(); } else { break; }
                }
                out.push(match w.as_str() {
                    "true" => Tok::True,
                    "false" => Tok::False,
                    "null" => Tok::Null,
                    _ => return Err(JsonError::UnexpectedChar(c, i)),
                });
            }
            other => return Err(JsonError::UnexpectedChar(other, i)),
        }
    }
    Ok(out)
}

struct Parser<I: Iterator<Item = Tok>> { toks: Peekable<I> }

impl<I: Iterator<Item = Tok>> Parser<I> {
    fn next(&mut self) -> Result<Tok, JsonError> { self.toks.next().ok_or(JsonError::UnexpectedEnd) }
    fn value(&mut self) -> Result<Value, JsonError> {
        Ok(match self.next()? {
            Tok::Null => Value::Null,
            Tok::True => Value::Bool(true),
            Tok::False => Value::Bool(false),
            Tok::Num(n) => Value::Num(n),
            Tok::Str(s) => Value::Str(s),
            Tok::LBrack => {
                let mut items = vec![];
                if self.toks.peek() == Some(&Tok::RBrack) { self.next()?; return Ok(Value::Arr(items)); }
                loop {
                    items.push(self.value()?);
                    match self.next()? { Tok::Comma => continue, Tok::RBrack => break, t => return Err(JsonError::UnexpectedToken(t)) }
                }
                Value::Arr(items)
            }
            Tok::LBrace => {
                let mut map = BTreeMap::new();
                if let Some(Tok::RBrace) = self.toks.peek() { self.next()?; return Ok(Value::Obj(map)); }
                loop {
                    let key = match self.next()? { Tok::Str(s) => s, t => return Err(JsonError::UnexpectedToken(t)) };
                    match self.next()? { Tok::Colon => {}, t => return Err(JsonError::UnexpectedToken(t)) }
                    let v = self.value()?;
                    map.insert(key, v);
                    match self.next()? { Tok::Comma => {}, Tok::RBrace => break, t => return Err(JsonError::UnexpectedToken(t)) }
                }
                Value::Obj(map)
            }
            t => return Err(JsonError::UnexpectedToken(t)),
        })
    }
}

fn parse(src: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let toks = lex(src)?;
    let mut p = Parser { toks: toks.into_iter().peekable() };
    let v = p.value()?;
    if let Some(t) = p.toks.next() { return Err(Box::new(JsonError::UnexpectedToken(t))); }
    Ok(v)
}

fn escape(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => { write!(out, "\\u{:04x}", c as u32).unwrap(); }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn pretty(v: &Value, indent: usize, out: &mut String) {
    let pad = "  ".repeat(indent);
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(&b.to_string()),
        Value::Num(n) if n.fract() == 0.0 && n.abs() < 1e15 => write!(out, "{}", *n as i64).unwrap(),
        Value::Num(n) => write!(out, "{}", n).unwrap(),
        Value::Str(s) => escape(s, out),
        Value::Arr(a) if a.is_empty() => out.push_str("[]"),
        Value::Arr(a) => {
            out.push_str("[\n");
            for (i, x) in a.iter().enumerate() {
                out.push_str(&pad); out.push_str("  ");
                pretty(x, indent + 1, out);
                if i + 1 < a.len() { out.push(','); }
                out.push('\n');
            }
            out.push_str(&pad); out.push(']');
        }
        Value::Obj(m) => {
            out.push_str("{\n");
            let n = m.len();
            for (i, (k, x)) in m.iter().enumerate() {
                write!(out, "{pad}  ").unwrap();
                escape(k, out);
                out.push_str(": ");
                pretty(x, indent + 1, out);
                out.push_str(if i + 1 < n { ",\n" } else { "\n" });
            }
            out.push_str(&pad); out.push('}');
        }
    }
}

fn main() {
    let src = r#"{"name": "rust\tin \"python\"", "version": 1.5, "tags": ["a", "b\u00e9", []],
        "nested": {"ok": true, "nothing": null, "neg": -12, "exp": 2.5e-3, "big": 1e20},
        "empty": {}}"#;
    let v = parse(src).expect("valid json");
    let mut out = String::new();
    pretty(&v, 0, &mut out);
    println!("{}", out);
    let again = parse(&out).unwrap();
    println!("round trip equal: {}", again == v);
    if let Value::Obj(m) = &v {
        println!("keys: {:?}", m.keys().collect::<Vec<_>>());
        if let Some(Value::Arr(tags)) = m.get("tags") { println!("tags[1] = {:?}", tags[1]); }
    }
    for bad in ["[1, 2", "{\"a\" 1}", "[1,]", "tru", "\"\\q\"", "[1] 2", "@", "-"] {
        match parse(bad) {
            Ok(v) => println!("{bad:>10} -> ok {v:?}"),
            Err(e) => println!("{bad:>10} -> error: {e}"),
        }
    }
    println!("{:?}", parse("[1, 2.0, \"x\"]").unwrap());
}
