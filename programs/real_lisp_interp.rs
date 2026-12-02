use std::collections::HashMap;
use std::fmt;
use std::iter::Peekable;
use std::rc::Rc;
use std::str::Chars;

#[derive(Clone)]
enum Expr { Num(f64), Sym(String), List(Vec<Expr>), Func(fn(&[Expr]) -> Result<Expr, String>), Lambda(Rc<Lambda>), Bool(bool), Nil }

struct Lambda { params: Vec<String>, body: Expr }

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Num(n) => write!(f, "{}", n),
            Expr::Sym(s) => write!(f, "{}", s),
            Expr::Bool(b) => write!(f, "{}", if *b { "#t" } else { "#f" }),
            Expr::Nil => write!(f, "nil"),
            Expr::Func(_) => write!(f, "<builtin>"),
            Expr::Lambda(l) => write!(f, "<lambda/{}>", l.params.len()),
            Expr::List(items) => {
                write!(f, "(")?;
                for (i, it) in items.iter().enumerate() {
                    if i > 0 { write!(f, " ")?; }
                    write!(f, "{}", it)?;
                }
                write!(f, ")")
            }
        }
    }
}

fn tokenize(src: &str) -> Vec<String> {
    let mut out = vec![];
    let mut it: Peekable<Chars> = src.chars().peekable();
    while let Some(&c) = it.peek() {
        match c {
            '(' | ')' | '\'' => { out.push(c.to_string()); it.next(); }
            c if c.is_whitespace() => { it.next(); }
            ';' => { while it.next_if(|&c| c != '\n').is_some() {} }
            _ => {
                let mut s = String::new();
                while let Some(&c) = it.peek() {
                    if c.is_whitespace() || c == '(' || c == ')' { break; }
                    s.push(c);
                    it.next();
                }
                out.push(s);
            }
        }
    }
    out
}

fn parse(toks: &[String], pos: &mut usize) -> Result<Expr, String> {
    let t = toks.get(*pos).ok_or("unexpected EOF")?;
    *pos += 1;
    match t.as_str() {
        "(" => {
            let mut list = vec![];
            loop {
                match toks.get(*pos).map(String::as_str) {
                    None => return Err("missing )".into()),
                    Some(")") => { *pos += 1; return Ok(Expr::List(list)); }
                    Some(_) => list.push(parse(toks, pos)?),
                }
            }
        }
        ")" => Err("unexpected )".into()),
        "'" => Ok(Expr::List(vec![Expr::Sym("quote".into()), parse(toks, pos)?])),
        "#t" => Ok(Expr::Bool(true)),
        "#f" => Ok(Expr::Bool(false)),
        s => Ok(s.parse::<f64>().map(Expr::Num).unwrap_or_else(|_| Expr::Sym(s.to_string()))),
    }
}

fn read(src: &str) -> Result<Expr, String> {
    let toks = tokenize(src);
    let mut pos = 0;
    let e = parse(&toks, &mut pos)?;
    if pos < toks.len() { return Err(format!("trailing tokens: {:?}", &toks[pos..])); }
    Ok(e)
}

fn nums(args: &[Expr]) -> Result<Vec<f64>, String> {
    args.iter().map(|a| match a { Expr::Num(n) => Ok(*n), other => Err(format!("not a number: {}", other)) }).collect()
}

fn env() -> HashMap<String, Expr> {
    let mut e: HashMap<String, Expr> = HashMap::new();
    e.insert("+".into(), Expr::Func(|a| Ok(Expr::Num(nums(a)?.iter().sum()))));
    e.insert("*".into(), Expr::Func(|a| Ok(Expr::Num(nums(a)?.iter().product()))));
    e.insert("-".into(), Expr::Func(|a| { let n = nums(a)?; let (f, r) = n.split_first().ok_or("- needs args")?; Ok(Expr::Num(if r.is_empty() { -f } else { f - r.iter().sum::<f64>() })) }));
    e.insert("<".into(), Expr::Func(|a| { let n = nums(a)?; Ok(Expr::Bool(n.windows(2).all(|w| w[0] < w[1]))) }));
    e.insert("=".into(), Expr::Func(|a| { let n = nums(a)?; Ok(Expr::Bool(n.windows(2).all(|w| w[0] == w[1]))) }));
    e.insert("list".into(), Expr::Func(|a| Ok(Expr::List(a.to_vec()))));
    e.insert("len".into(), Expr::Func(|a| match a { [Expr::List(l)] => Ok(Expr::Num(l.len() as f64)), _ => Err("len expects a list".into()) }));
    e
}

fn eval(x: &Expr, env: &mut HashMap<String, Expr>, depth: usize) -> Result<Expr, String> {
    if depth > 200 { return Err("recursion too deep".into()); }
    match x {
        Expr::Sym(s) => env.get(s).cloned().ok_or_else(|| format!("unbound symbol '{}'", s)),
        Expr::List(items) if items.is_empty() => Ok(Expr::Nil),
        Expr::List(items) => {
            if let Expr::Sym(head) = &items[0] {
                match head.as_str() {
                    "quote" => return Ok(items[1].clone()),
                    "if" => {
                        let c = eval(&items[1], env, depth + 1)?;
                        let branch = if !matches!(c, Expr::Bool(false) | Expr::Nil) { &items[2] } else { items.get(3).unwrap_or(&Expr::Nil) };
                        return eval(branch, env, depth + 1);
                    }
                    "define" => {
                        let Expr::Sym(name) = &items[1] else { return Err("define needs a symbol".into()) };
                        let v = eval(&items[2], env, depth + 1)?;
                        env.insert(name.clone(), v);
                        return Ok(Expr::Sym(name.clone()));
                    }
                    "lambda" => {
                        let Expr::List(ps) = &items[1] else { return Err("bad lambda".into()) };
                        let params = ps.iter().map(|p| p.to_string()).collect();
                        return Ok(Expr::Lambda(Rc::new(Lambda { params, body: items[2].clone() })));
                    }
                    _ => {}
                }
            }
            let f = eval(&items[0], env, depth + 1)?;
            let args = items[1..].iter().map(|a| eval(a, env, depth + 1)).collect::<Result<Vec<_>, _>>()?;
            match f {
                Expr::Func(func) => func(&args),
                Expr::Lambda(l) => {
                    if l.params.len() != args.len() { return Err(format!("arity mismatch: want {}, got {}", l.params.len(), args.len())); }
                    let saved: Vec<(String, Option<Expr>)> = l.params.iter().map(|p| (p.clone(), env.get(p).cloned())).collect();
                    for (p, a) in l.params.iter().zip(args) { env.insert(p.clone(), a); }
                    let r = eval(&l.body, env, depth + 1);
                    for (p, old) in saved { match old { Some(v) => { env.insert(p, v); } None => { env.remove(&p); } } }
                    r
                }
                other => Err(format!("not callable: {}", other)),
            }
        }
        other => Ok(other.clone()),
    }
}

fn main() {
    let mut e = env();
    let program = [
        "(+ 1 2 (* 3 4))", "(define sq (lambda (x) (* x x)))", "(sq 12)",
        "(define fact (lambda (n) (if (< n 2) 1 (* n (fact (- n 1))))))", "(fact 10)", "(fact 20)",
        "(define fib (lambda (n) (if (< n 2) n (+ (fib (- n 1)) (fib (- n 2))))))", "(fib 12)",
        "'(a b (c d))", "(list 1 2 (+ 1 2))", "(len (list 1 2 3))", "(- 5)", "(- 10 1 2)", "(= 2 2 2)",
        "(undefined 1)", "(sq 1 2)", "(+ 1 #t)", "(1 2)", "(+ 1 2", ")", "1 2", "(if #f 1)", "()", "; comment only\n(+ 0.5 0.25)",
        "(define loop (lambda (n) (loop n)))", "(loop 1)",
    ];
    for src in program {
        let result = read(src).and_then(|x| eval(&x, &mut e, 0));
        match result {
            Ok(v) => println!("{:<40} => {}", src.replace('\n', " "), v),
            Err(err) => println!("{:<40} !! {}", src.replace('\n', " "), err),
        }
    }
    println!("{:?}", tokenize("(a 'b \"c\")"));
}
