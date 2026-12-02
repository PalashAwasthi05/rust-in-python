use std::collections::HashMap;
use std::fmt;
use std::io::{BufRead, Cursor};
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
enum Tok { Num(f64), Ident(String), Op(char), LParen, RParen, Comma, Assign }

#[derive(Debug)]
enum CalcError { Lex(char, usize), Parse(String), UnknownVar(String), UnknownFn(String), DivZero, Arity(&'static str, usize) }

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::Lex(c, at) => write!(f, "unexpected {:?} at column {}", c, at + 1),
            CalcError::Parse(m) => write!(f, "parse error: {}", m),
            CalcError::UnknownVar(v) => write!(f, "unknown variable '{}'", v),
            CalcError::UnknownFn(v) => write!(f, "unknown function '{}'", v),
            CalcError::DivZero => f.write_str("division by zero"),
            CalcError::Arity(name, n) => write!(f, "{}() expects {} argument{}", name, n, if *n == 1 { "" } else { "s" }),
        }
    }
}

fn lex(src: &str) -> Result<Vec<Tok>, CalcError> {
    let mut out = vec![];
    let mut it: Peekable<std::iter::Enumerate<Chars>> = src.chars().enumerate().peekable();
    while let Some(&(i, c)) = it.peek() {
        match c {
            ' ' | '\t' => { it.next(); }
            '0'..='9' | '.' => {
                let mut s = String::new();
                while let Some(&(_, d)) = it.peek() {
                    if d.is_ascii_digit() || d == '.' || d == 'e' { s.push(d); it.next(); } else { break; }
                }
                out.push(Tok::Num(s.parse().map_err(|_| CalcError::Lex(c, i))?));
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut s = String::new();
                while let Some((_, d)) = it.next_if(|&(_, d)| d.is_alphanumeric() || d == '_') { s.push(d); }
                out.push(Tok::Ident(s));
            }
            '+' | '-' | '*' | '/' | '%' | '^' => { out.push(Tok::Op(c)); it.next(); }
            '(' => { out.push(Tok::LParen); it.next(); }
            ')' => { out.push(Tok::RParen); it.next(); }
            ',' => { out.push(Tok::Comma); it.next(); }
            '=' => { out.push(Tok::Assign); it.next(); }
            other => return Err(CalcError::Lex(other, i)),
        }
    }
    Ok(out)
}

struct Parser<'a> { toks: &'a [Tok], pos: usize, vars: &'a HashMap<String, f64> }

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Tok> { self.toks.get(self.pos) }
    fn bump(&mut self) -> Option<Tok> { let t = self.toks.get(self.pos).cloned(); self.pos += 1; t }
    fn expr(&mut self) -> Result<f64, CalcError> {
        let mut v = self.term()?;
        while let Some(Tok::Op(op @ ('+' | '-'))) = self.peek().cloned() {
            self.pos += 1;
            let r = self.term()?;
            if op == '+' { v += r } else { v -= r }
        }
        Ok(v)
    }
    fn term(&mut self) -> Result<f64, CalcError> {
        let mut v = self.power()?;
        loop {
            match self.peek() {
                Some(Tok::Op(op)) if "*/%".contains(*op) => {
                    let op = *op;
                    self.pos += 1;
                    let r = self.power()?;
                    v = match op {
                        '*' => v * r,
                        _ if r == 0.0 => return Err(CalcError::DivZero),
                        '/' => v / r,
                        _ => v % r,
                    };
                }
                _ => return Ok(v),
            }
        }
    }
    fn power(&mut self) -> Result<f64, CalcError> {
        let base = self.unary()?;
        if self.peek() == Some(&Tok::Op('^')) { self.pos += 1; Ok(base.powf(self.power()?)) } else { Ok(base) }
    }
    fn unary(&mut self) -> Result<f64, CalcError> {
        if self.peek() == Some(&Tok::Op('-')) { self.pos += 1; return Ok(-self.unary()?); }
        self.atom()
    }
    fn atom(&mut self) -> Result<f64, CalcError> {
        match self.bump() {
            Some(Tok::Num(n)) => Ok(n),
            Some(Tok::LParen) => {
                let v = self.expr()?;
                match self.bump() { Some(Tok::RParen) => Ok(v), t => Err(CalcError::Parse(format!("expected ')', got {:?}", t))) }
            }
            Some(Tok::Ident(name)) if self.peek() == Some(&Tok::LParen) => {
                self.pos += 1;
                let mut args = vec![];
                if self.peek() != Some(&Tok::RParen) {
                    loop {
                        args.push(self.expr()?);
                        if self.peek() == Some(&Tok::Comma) { self.pos += 1; } else { break; }
                    }
                }
                if self.bump() != Some(Tok::RParen) { return Err(CalcError::Parse("unclosed call".into())); }
                let one = |n: &'static str| if args.len() == 1 { Ok(args[0]) } else { Err(CalcError::Arity(n, 1)) };
                match name.as_str() {
                    "sqrt" => Ok(one("sqrt")?.sqrt()),
                    "abs" => Ok(one("abs")?.abs()),
                    "ln" => Ok(one("ln")?.ln()),
                    "max" => args.iter().copied().reduce(f64::max).ok_or(CalcError::Arity("max", 1)),
                    "hypot" if args.len() == 2 => Ok(args[0].hypot(args[1])),
                    "hypot" => Err(CalcError::Arity("hypot", 2)),
                    _ => Err(CalcError::UnknownFn(name)),
                }
            }
            Some(Tok::Ident(name)) => self.vars.get(&name).copied().ok_or(CalcError::UnknownVar(name)),
            other => Err(CalcError::Parse(format!("unexpected {:?}", other))),
        }
    }
}

fn run_line(line: &str, vars: &mut HashMap<String, f64>) -> Result<Option<(String, f64)>, CalcError> {
    let toks = lex(line)?;
    if toks.is_empty() { return Ok(None); }
    let (target, body) = match toks.as_slice() {
        [Tok::Ident(n), Tok::Assign, rest @ ..] => (n.clone(), rest),
        all => ("_".to_string(), all),
    };
    let mut p = Parser { toks: body, pos: 0, vars };
    let v = p.expr()?;
    if p.pos < body.len() { return Err(CalcError::Parse(format!("trailing tokens from {}", p.pos))); }
    vars.insert(target.clone(), v);
    Ok(Some((target, v)))
}

const SCRIPT: &str = "1 + 2 * 3
(1 + 2) * 3
2 ^ 3 ^ 2
-2 ^ 2
x = 10 / 4
y = x * 2 - 0.5
sqrt(y) + abs(-3)
max(1, 7.5, x, 3)
hypot(3, 4)
hypot(3)
10 % 4 + 1e3
1 / 0
z + 1
foo(2)
3 $ 4
(1 + 2
_ * 2

ln(0)
0.1 + 0.2
1 2
";

fn main() {
    let mut vars = HashMap::new();
    vars.insert("pi".to_string(), std::f64::consts::PI);
    for line in Cursor::new(SCRIPT).lines().map(Result::unwrap) {
        match run_line(&line, &mut vars) {
            Ok(Some((name, v))) => println!("{:<20} {} = {}", line, name, v),
            Ok(None) => println!("(blank)"),
            Err(e) => println!("{:<20} error: {}", line, e),
        }
    }
    let mut names: Vec<_> = vars.iter().collect();
    names.sort_by(|a, b| a.0.cmp(b.0));
    println!("{:?}", names);
}
