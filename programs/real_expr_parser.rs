use std::collections::HashMap;
use std::fmt;
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Ident(String),
    Op(char),
    LParen,
    RParen,
}

#[derive(Debug)]
enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    Bin(Box<Expr>, char, Box<Expr>),
    Call(String, Vec<Expr>),
}

#[derive(Debug, PartialEq)]
enum EvalError {
    UnknownVar(String),
    UnknownFn(String),
    DivZero,
    Arity { name: String, expected: usize, got: usize },
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EvalError::UnknownVar(v) => write!(f, "unknown variable '{v}'"),
            EvalError::UnknownFn(n) => write!(f, "unknown function '{n}'"),
            EvalError::DivZero => f.write_str("division by zero"),
            EvalError::Arity { name, expected, got } => write!(f, "{name} expects {expected} args, got {got}"),
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Expr::Num(n) => write!(f, "{n}"),
            Expr::Var(v) => write!(f, "{v}"),
            Expr::Neg(e) => write!(f, "(-{e})"),
            Expr::Bin(l, op, r) => write!(f, "({l} {op} {r})"),
            Expr::Call(name, args) => {
                write!(f, "{name}(")?;
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{a}")?;
                }
                write!(f, ")")
            }
        }
    }
}

fn lex(src: &str) -> Result<Vec<Token>, String> {
    let mut chars: Peekable<Chars> = src.chars().peekable();
    let mut out = Vec::new();
    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\t' => {
                chars.next();
            }
            '0'..='9' | '.' => {
                let mut s = String::new();
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_digit() || d == '.' {
                        s.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                out.push(Token::Num(s.parse().map_err(|e| format!("bad number {s:?}: {e}"))?));
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let s: String = std::iter::from_fn(|| chars.next_if(|c| c.is_alphanumeric() || *c == '_')).collect();
                out.push(Token::Ident(s));
            }
            '+' | '-' | '*' | '/' | '^' | ',' => {
                out.push(Token::Op(c));
                chars.next();
            }
            '(' => {
                out.push(Token::LParen);
                chars.next();
            }
            ')' => {
                out.push(Token::RParen);
                chars.next();
            }
            other => return Err(format!("unexpected character {other:?}")),
        }
    }
    Ok(out)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }
    fn next(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        t
    }
    fn expr(&mut self) -> Result<Expr, String> {
        let mut lhs = self.term()?;
        while let Some(Token::Op(op @ ('+' | '-'))) = self.peek().cloned() {
            self.next();
            lhs = Expr::Bin(Box::new(lhs), op, Box::new(self.term()?));
        }
        Ok(lhs)
    }
    fn term(&mut self) -> Result<Expr, String> {
        let mut lhs = self.factor()?;
        while let Some(Token::Op(op @ ('*' | '/'))) = self.peek().cloned() {
            self.next();
            lhs = Expr::Bin(Box::new(lhs), op, Box::new(self.factor()?));
        }
        Ok(lhs)
    }
    fn factor(&mut self) -> Result<Expr, String> {
        let base = self.unary()?;
        if let Some(Token::Op('^')) = self.peek() {
            self.next();
            return Ok(Expr::Bin(Box::new(base), '^', Box::new(self.factor()?)));
        }
        Ok(base)
    }
    fn unary(&mut self) -> Result<Expr, String> {
        match self.next() {
            Some(Token::Op('-')) => Ok(Expr::Neg(Box::new(self.unary()?))),
            Some(Token::Num(n)) => Ok(Expr::Num(n)),
            Some(Token::Ident(name)) => {
                if self.peek() == Some(&Token::LParen) {
                    self.next();
                    let mut args = Vec::new();
                    if self.peek() != Some(&Token::RParen) {
                        loop {
                            args.push(self.expr()?);
                            match self.next() {
                                Some(Token::Op(',')) => continue,
                                Some(Token::RParen) => break,
                                t => return Err(format!("expected ',' or ')', found {t:?}")),
                            }
                        }
                    } else {
                        self.next();
                    }
                    Ok(Expr::Call(name, args))
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Some(Token::LParen) => {
                let e = self.expr()?;
                match self.next() {
                    Some(Token::RParen) => Ok(e),
                    t => Err(format!("expected ')', found {t:?}")),
                }
            }
            t => Err(format!("unexpected token {t:?}")),
        }
    }
}

fn eval(e: &Expr, vars: &HashMap<&str, f64>) -> Result<f64, EvalError> {
    Ok(match e {
        Expr::Num(n) => *n,
        Expr::Var(v) => *vars.get(v.as_str()).ok_or_else(|| EvalError::UnknownVar(v.clone()))?,
        Expr::Neg(inner) => -eval(inner, vars)?,
        Expr::Bin(l, op, r) => {
            let (a, b) = (eval(l, vars)?, eval(r, vars)?);
            match op {
                '+' => a + b,
                '-' => a - b,
                '*' => a * b,
                '/' if b == 0.0 => return Err(EvalError::DivZero),
                '/' => a / b,
                '^' => a.powf(b),
                _ => unreachable!(),
            }
        }
        Expr::Call(name, args) => {
            let vals = args.iter().map(|a| eval(a, vars)).collect::<Result<Vec<_>, _>>()?;
            let need = |n: usize| if vals.len() == n { Ok(()) } else { Err(EvalError::Arity { name: name.clone(), expected: n, got: vals.len() }) };
            match name.as_str() {
                "sqrt" => { need(1)?; vals[0].sqrt() }
                "max" => vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                "min" => vals.iter().copied().fold(f64::INFINITY, f64::min),
                "hypot" => { need(2)?; vals[0].hypot(vals[1]) }
                _ => return Err(EvalError::UnknownFn(name.clone())),
            }
        }
    })
}

fn main() {
    let vars: HashMap<&str, f64> = [("x", 3.0), ("y", 4.0), ("pi", std::f64::consts::PI)].into_iter().collect();
    let inputs = [
        "1 + 2 * 3",
        "(1 + 2) * 3",
        "2 ^ 3 ^ 2",
        "-x + y * 2",
        "sqrt(x*x + y*y)",
        "hypot(x, y) / 0",
        "max(1, 7, 3) - min(4, 2)",
        "z + 1",
        "foo(1)",
        "sqrt(1, 2)",
        "2 * (3 + 4",
        "3 $ 4",
        "1.2.3",
        "pi * 2",
        "max()",
    ];
    for src in inputs {
        let tokens = match lex(src) {
            Ok(t) => t,
            Err(e) => {
                println!("{src:<26} lex error: {e}");
                continue;
            }
        };
        let mut p = Parser { tokens, pos: 0 };
        match p.expr() {
            Err(e) => println!("{src:<26} parse error: {e}"),
            Ok(ast) => match eval(&ast, &vars) {
                Ok(v) => println!("{src:<26} {ast} = {v:.4}"),
                Err(e) => println!("{src:<26} {ast} -> error: {e} [{e:?}]"),
            },
        }
    }
}
