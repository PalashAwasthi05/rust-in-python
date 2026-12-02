use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Token { Num(f64), Ident(String), Op(char), LParen, RParen, Assign, Comma }

#[derive(Debug, PartialEq)]
enum EvalError { Lex(usize, char), Syntax(String), Unknown(String), DivZero, Arity { name: String, want: usize, got: usize } }

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Lex(pos, c) => write!(f, "unexpected character '{}' at {}", c, pos),
            Self::Syntax(m) => write!(f, "syntax error: {}", m),
            Self::Unknown(n) => write!(f, "unknown name '{n}'"),
            Self::DivZero => write!(f, "division by zero"),
            Self::Arity { name, want, got } => write!(f, "{name}() takes {want} args, {got} given"),
        }
    }
}

type Res<T> = Result<T, EvalError>;

fn tokenize(s: &str) -> Res<Vec<Token>> {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_whitespace() { i += 1; continue; }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.' || bytes[i] == b'e') { i += 1; }
            let text = &s[start..i];
            out.push(Token::Num(text.parse().map_err(|_| EvalError::Syntax(format!("bad number {text}")))?));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') { i += 1; }
            out.push(Token::Ident(s[start..i].to_owned()));
            continue;
        }
        out.push(match c {
            '+' | '-' | '*' | '/' | '%' | '^' => Token::Op(c),
            '(' => Token::LParen,
            ')' => Token::RParen,
            '=' => Token::Assign,
            ',' => Token::Comma,
            _ => return Err(EvalError::Lex(i, c)),
        });
        i += 1;
    }
    Ok(out)
}

struct Interp { vars: HashMap<String, f64>, toks: Vec<Token>, pos: usize }

fn prec(op: char) -> Option<(u8, bool)> {
    match op { '+' | '-' => Some((1, false)), '*' | '/' | '%' => Some((2, false)), '^' => Some((3, true)), _ => None }
}

impl Interp {
    fn peek(&self) -> Option<&Token> { self.toks.get(self.pos) }
    fn bump(&mut self) -> Option<Token> { let t = self.toks.get(self.pos).cloned(); self.pos += 1; t }
    fn expect(&mut self, t: Token) -> Res<()> {
        match self.bump() {
            Some(ref got) if *got == t => Ok(()),
            got => Err(EvalError::Syntax(format!("expected {:?}, found {:?}", t, got))),
        }
    }
    fn primary(&mut self) -> Res<f64> {
        match self.bump() {
            Some(Token::Num(n)) => Ok(n),
            Some(Token::Op('-')) => Ok(-self.expr(3)?),
            Some(Token::LParen) => { let v = self.expr(0)?; self.expect(Token::RParen)?; Ok(v) }
            Some(Token::Ident(name)) => {
                if self.peek() == Some(&Token::LParen) {
                    self.bump();
                    let mut args = Vec::new();
                    if self.peek() != Some(&Token::RParen) {
                        loop {
                            args.push(self.expr(0)?);
                            if self.peek() == Some(&Token::Comma) { self.bump(); } else { break; }
                        }
                    }
                    self.expect(Token::RParen)?;
                    call(&name, &args)
                } else {
                    self.vars.get(&name).copied().ok_or(EvalError::Unknown(name))
                }
            }
            other => Err(EvalError::Syntax(format!("unexpected {:?}", other))),
        }
    }
    fn expr(&mut self, min: u8) -> Res<f64> {
        let mut lhs = self.primary()?;
        while let Some(&Token::Op(op)) = self.peek() {
            let Some((p, right)) = prec(op) else { break };
            if p < min { break; }
            self.bump();
            let rhs = self.expr(if right { p } else { p + 1 })?;
            lhs = match op {
                '+' => lhs + rhs,
                '-' => lhs - rhs,
                '*' => lhs * rhs,
                '/' if rhs == 0.0 => return Err(EvalError::DivZero),
                '/' => lhs / rhs,
                '%' => lhs % rhs,
                '^' => lhs.powf(rhs),
                _ => unreachable!(),
            };
        }
        Ok(lhs)
    }
    fn run(&mut self, line: &str) -> Res<Option<f64>> {
        self.toks = tokenize(line)?;
        self.pos = 0;
        if let [Token::Ident(name), Token::Assign, ..] = self.toks.as_slice() {
            let name = name.clone();
            self.pos = 2;
            let v = self.expr(0)?;
            self.vars.insert(name, v);
            return Ok(None);
        }
        let v = self.expr(0)?;
        if self.pos < self.toks.len() {
            return Err(EvalError::Syntax(format!("trailing {:?}", &self.toks[self.pos..])));
        }
        Ok(Some(v))
    }
}

fn call(name: &str, args: &[f64]) -> Res<f64> {
    let want = match name { "sqrt" | "abs" | "ln" => 1, "max" | "min" | "hypot" => 2, _ => return Err(EvalError::Unknown(name.to_string())) };
    if args.len() != want { return Err(EvalError::Arity { name: name.into(), want, got: args.len() }); }
    Ok(match name {
        "sqrt" => args[0].sqrt(),
        "abs" => args[0].abs(),
        "ln" => args[0].ln(),
        "max" => args[0].max(args[1]),
        "min" => args[0].min(args[1]),
        _ => args[0].hypot(args[1]),
    })
}

fn main() {
    let mut it = Interp { vars: HashMap::from([("pi".to_string(), std::f64::consts::PI)]), toks: vec![], pos: 0 };
    let program = [
        "1 + 2 * 3", "(1 + 2) * 3", "2 ^ 3 ^ 2", "-2 ^ 2", "10 / 4 - 1", "7 % 3 + 0.5",
        "x = 4", "y = x * x + 1", "y", "sqrt(y - 1) + abs(-3)", "max(x, y) / min(2, 8)",
        "hypot(3, 4)", "pi * 2", "ln(1)", "1 / 0", "z + 1", "foo(1)", "max(1)", "1 +", "(1 + 2", "3 $ 4", "1 2",
        "0.1 + 0.2", "1e3", "big = 2 ^ 60", "big + 1", "1 / 3", "1..2", "2 ^ 0.5", "-7 % 3",
    ];
    for line in program {
        match it.run(line) {
            Ok(Some(v)) => println!("{:<24} = {}", line, v),
            Ok(None) => println!("{:<24} ok", line),
            Err(e) => println!("{:<24} ! {}", line, e),
        }
    }
    let mut names: Vec<_> = it.vars.iter().map(|(k, v)| format!("{k}={v:.3}")).collect();
    names.sort();
    println!("{}", names.join(" "));
    println!("{:?}", tokenize("a=(1.5,b)").unwrap());
    println!("{:?}", it.run("1 / 0"));
    println!("{:?}", it.run("q"));
}
