use std::cmp::Ordering;
use std::io::{self, BufRead, Cursor, Write};

struct Game {
    secret: u32,
    attempts: Vec<u32>,
}

impl Game {
    fn new(secret: u32) -> Self {
        Game { secret, attempts: Vec::new() }
    }

    fn guess(&mut self, value: u32) -> Ordering {
        self.attempts.push(value);
        value.cmp(&self.secret)
    }
}

fn play<R: BufRead, W: Write>(input: R, out: &mut W, secret: u32) -> io::Result<Option<usize>> {
    let mut game = Game::new(secret);
    writeln!(out, "Guess the number!")?;
    for line in input.lines() {
        let line = line?;
        writeln!(out, "Please input your guess.")?;
        let guess: u32 = match line.trim().parse() {
            Ok(num) => num,
            Err(e) => {
                writeln!(out, "  '{}' is not a number: {}", line.trim(), e)?;
                continue;
            }
        };
        writeln!(out, "You guessed: {guess}")?;
        match game.guess(guess) {
            Ordering::Less => writeln!(out, "Too small!")?,
            Ordering::Greater => writeln!(out, "Too big!")?,
            Ordering::Equal => {
                writeln!(out, "You win!")?;
                return Ok(Some(game.attempts.len()));
            }
        }
    }
    writeln!(out, "Out of guesses; attempts were {:?}", game.attempts)?;
    Ok(None)
}

fn main() -> io::Result<()> {
    let sessions = [
        (42, "50\n25\nabc\n37\n\n43\n42\n99\n"),
        (7, "1\n2\n-3\n3.5\n10\n"),
        (100, "100\n"),
    ];
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    for (i, (secret, script)) in sessions.iter().enumerate() {
        writeln!(handle, "== session {} ==", i + 1)?;
        let cursor = Cursor::new(script.as_bytes());
        match play(cursor, &mut handle, *secret)? {
            Some(n) => writeln!(handle, "Solved in {n} attempt{}", if n == 1 { "" } else { "s" })?,
            None => writeln!(handle, "Gave up")?,
        }
    }
    let mut buffer = Vec::new();
    let result = play(Cursor::new("5\n6\n"), &mut buffer, 6)?;
    let text = String::from_utf8(buffer).unwrap();
    println!("captured {} lines, result {:?}", text.lines().count(), result);
    println!("last line: {:?}", text.lines().last());
    Ok(())
}
