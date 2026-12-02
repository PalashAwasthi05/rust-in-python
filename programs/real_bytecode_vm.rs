use std::collections::HashMap;
use std::fmt;
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
enum Tok { Num(i64), Id(String), Sym(char), Kw(&'static str), Eof }

struct Lexer<'a> { chars: Peekable<Chars<'a>>, line: u32 }

impl<'a> Lexer<'a> {
    fn new(src: &'a str) -> Self { Lexer { chars: src.chars().peekable(), line: 1 } }
    fn next_tok(&mut self) -> Result<Tok, String> {
        while let Some(&c) = self.chars.peek() {
            if c == '\n' { self.line += 1; }
            if c.is_whitespace() { self.chars.next(); } else if c == '#' {
                while self.chars.next_if(|&c| c != '\n').is_some() {}
            } else { break; }
        }
        let Some(c) = self.chars.next() else { return Ok(Tok::Eof) };
        if c.is_ascii_digit() {
            let mut n = c.to_digit(10).unwrap() as i64;
            while let Some(d) = self.chars.peek().and_then(|c| c.to_digit(10)) {
                n = n.checked_mul(10).and_then(|n| n.checked_add(d as i64)).ok_or_else(|| format!("line {}: number too large", self.line))?;
                self.chars.next();
            }
            return Ok(Tok::Num(n));
        }
        if c.is_alphabetic() || c == '_' {
            let mut s = String::from(c);
            while let Some(c) = self.chars.next_if(|c| c.is_alphanumeric() || *c == '_') { s.push(c); }
            return Ok(match s.as_str() {
                "let" => Tok::Kw("let"), "while" => Tok::Kw("while"), "print" => Tok::Kw("print"),
                "if" => Tok::Kw("if"), "else" => Tok::Kw("else"), "end" => Tok::Kw("end"), "do" => Tok::Kw("do"),
                _ => Tok::Id(s),
            });
        }
        if "+-*/%<>=(){};!".contains(c) { return Ok(Tok::Sym(c)); }
        Err(format!("line {}: unexpected {:?}", self.line, c))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op { Push(i64), Load(u8), Store(u8), Add, Sub, Mul, Div, Mod, Lt, Gt, Eq, Not, Jmp(usize), Jz(usize), Print, Halt }

struct Compiler<'a> { lex: Lexer<'a>, cur: Tok, code: Vec<Op>, vars: HashMap<String, u8> }

impl<'a> Compiler<'a> {
    fn new(src: &'a str) -> Result<Self, String> {
        let mut lex = Lexer::new(src);
        let cur = lex.next_tok()?;
        Ok(Compiler { lex, cur, code: Vec::new(), vars: HashMap::new() })
    }
    fn advance(&mut self) -> Result<Tok, String> { let next = self.lex.next_tok()?; Ok(std::mem::replace(&mut self.cur, next)) }
    fn expect(&mut self, t: Tok) -> Result<(), String> {
        if self.cur == t { self.advance()?; Ok(()) } else { Err(format!("line {}: expected {:?}, got {:?}", self.lex.line, t, self.cur)) }
    }
    fn slot(&mut self, name: &str) -> u8 {
        let n = self.vars.len() as u8;
        *self.vars.entry(name.to_string()).or_insert(n)
    }
    fn program(&mut self) -> Result<Vec<Op>, String> {
        while self.cur != Tok::Eof { self.stmt()?; }
        self.code.push(Op::Halt);
        Ok(std::mem::take(&mut self.code))
    }
    fn block(&mut self) -> Result<(), String> {
        while !matches!(self.cur, Tok::Kw("end") | Tok::Kw("else")) {
            if self.cur == Tok::Eof { return Err("unterminated block".into()); }
            self.stmt()?;
        }
        Ok(())
    }
    fn stmt(&mut self) -> Result<(), String> {
        match self.advance()? {
            Tok::Kw("let") => {
                let Tok::Id(name) = self.advance()? else { return Err("expected name".into()) };
                self.expect(Tok::Sym('='))?;
                self.expr()?;
                let s = self.slot(&name);
                self.code.push(Op::Store(s));
            }
            Tok::Kw("print") => { self.expr()?; self.code.push(Op::Print); }
            Tok::Kw("while") => {
                let top = self.code.len();
                self.expr()?;
                self.expect(Tok::Kw("do"))?;
                let jz = self.code.len();
                self.code.push(Op::Jz(0));
                self.block()?;
                self.expect(Tok::Kw("end"))?;
                self.code.push(Op::Jmp(top));
                self.code[jz] = Op::Jz(self.code.len());
            }
            Tok::Kw("if") => {
                self.expr()?;
                self.expect(Tok::Kw("do"))?;
                let jz = self.code.len();
                self.code.push(Op::Jz(0));
                self.block()?;
                if self.cur == Tok::Kw("else") {
                    self.advance()?;
                    let jmp = self.code.len();
                    self.code.push(Op::Jmp(0));
                    self.code[jz] = Op::Jz(self.code.len());
                    self.block()?;
                    self.code[jmp] = Op::Jmp(self.code.len());
                } else {
                    self.code[jz] = Op::Jz(self.code.len());
                }
                self.expect(Tok::Kw("end"))?;
            }
            t => return Err(format!("line {}: unexpected {:?}", self.lex.line, t)),
        }
        if self.cur == Tok::Sym(';') { self.advance()?; }
        Ok(())
    }
    fn expr(&mut self) -> Result<(), String> {
        self.arith()?;
        while let Tok::Sym(c @ ('<' | '>' | '=')) = self.cur {
            self.advance()?;
            self.arith()?;
            self.code.push(match c { '<' => Op::Lt, '>' => Op::Gt, _ => Op::Eq });
        }
        Ok(())
    }
    fn arith(&mut self) -> Result<(), String> {
        self.term()?;
        while let Tok::Sym(c @ ('+' | '-')) = self.cur {
            self.advance()?;
            self.term()?;
            self.code.push(if c == '+' { Op::Add } else { Op::Sub });
        }
        Ok(())
    }
    fn term(&mut self) -> Result<(), String> {
        self.atom()?;
        while let Tok::Sym(c @ ('*' | '/' | '%')) = self.cur {
            self.advance()?;
            self.atom()?;
            self.code.push(match c { '*' => Op::Mul, '/' => Op::Div, _ => Op::Mod });
        }
        Ok(())
    }
    fn atom(&mut self) -> Result<(), String> {
        match self.advance()? {
            Tok::Num(n) => self.code.push(Op::Push(n)),
            Tok::Id(name) => match self.vars.get(&name) {
                Some(&s) => self.code.push(Op::Load(s)),
                None => return Err(format!("undefined variable {}", name)),
            },
            Tok::Sym('(') => { self.expr()?; self.expect(Tok::Sym(')'))?; }
            Tok::Sym('!') => { self.atom()?; self.code.push(Op::Not); }
            t => return Err(format!("line {}: bad atom {:?}", self.lex.line, t)),
        }
        Ok(())
    }
}

#[derive(Debug)]
enum VmError { StackUnderflow(usize), DivByZero(usize), StepLimit }

impl fmt::Display for VmError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            VmError::StackUnderflow(pc) => write!(f, "stack underflow at pc={pc}"),
            VmError::DivByZero(pc) => write!(f, "division by zero at pc={pc}"),
            VmError::StepLimit => f.write_str("step limit exceeded"),
        }
    }
}

fn run(code: &[Op], out: &mut Vec<i64>, limit: usize) -> Result<usize, VmError> {
    let mut stack: Vec<i64> = Vec::with_capacity(16);
    let mut vars = [0i64; 16];
    let (mut pc, mut steps) = (0, 0);
    macro_rules! pop { () => { stack.pop().ok_or(VmError::StackUnderflow(pc))? } }
    loop {
        steps += 1;
        if steps > limit { return Err(VmError::StepLimit); }
        let op = code[pc];
        pc += 1;
        match op {
            Op::Push(n) => stack.push(n),
            Op::Load(s) => stack.push(vars[s as usize]),
            Op::Store(s) => vars[s as usize] = pop!(),
            Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Mod | Op::Lt | Op::Gt | Op::Eq => {
                let b = pop!();
                let a = pop!();
                stack.push(match op {
                    Op::Add => a.wrapping_add(b),
                    Op::Sub => a.wrapping_sub(b),
                    Op::Mul => a.wrapping_mul(b),
                    Op::Div => a.checked_div(b).ok_or(VmError::DivByZero(pc - 1))?,
                    Op::Mod => a.checked_rem(b).ok_or(VmError::DivByZero(pc - 1))?,
                    Op::Lt => (a < b) as i64,
                    Op::Gt => (a > b) as i64,
                    _ => i64::from(a == b),
                });
            }
            Op::Not => { let v = pop!(); stack.push((v == 0) as i64); }
            Op::Jmp(t) => pc = t,
            Op::Jz(t) => if pop!() == 0 { pc = t },
            Op::Print => out.push(pop!()),
            Op::Halt => return Ok(steps),
        }
    }
}

fn main() {
    let sources = [
        ("fib", "let a = 0; let b = 1; let i = 0;\nwhile i < 15 do print a; let t = a + b; let a = b; let b = t; let i = i + 1; end"),
        ("collatz", "let n = 27; let steps = 0;\nwhile !(n = 1) do\n  if n % 2 = 0 do let n = n / 2 else let n = 3 * n + 1 end\n  let steps = steps + 1\nend\nprint steps # comment\n"),
        ("gcd", "let a = 1071; let b = 462; while b > 0 do let t = a % b; let a = b; let b = t end print a"),
        ("divzero", "let x = 5; print x / (x - 5)"),
        ("forever", "let x = 0; while 1 do let x = x + 1 end"),
        ("undef", "print y"),
        ("lexerr", "let x = 3 @ 4"),
        ("unterminated", "while 1 do print 1"),
        ("overflow", "print 99999999999999999999"),
    ];
    for (name, src) in sources {
        let code = match Compiler::new(src).and_then(|mut c| c.program()) {
            Ok(c) => c,
            Err(e) => { println!("{name:>12}: compile error: {e}"); continue; }
        };
        let mut out = Vec::new();
        match run(&code, &mut out, 5000) {
            Ok(steps) => println!("{name:>12}: {} ops, {steps} steps, out={out:?}", code.len()),
            Err(e) => println!("{name:>12}: runtime error: {e} (out so far {:?})", out),
        }
    }
    let code = Compiler::new("let x = 2 * (3 + 4) print x").unwrap().program().unwrap();
    println!("{:?}", code);
    for (i, op) in code.iter().enumerate() { println!("{:04} {:?}", i, op); }
}
