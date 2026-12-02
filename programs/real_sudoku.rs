use std::fmt;

#[derive(Clone)]
struct Sudoku { grid: [[u8; 9]; 9], guesses: u32 }

impl Sudoku {
    fn parse(s: &str) -> Result<Self, String> {
        let digits: Vec<u8> = s.chars().filter(|c| !c.is_whitespace()).map(|c| match c {
            '.' | '0' => Ok(0),
            '1'..='9' => Ok(c.to_digit(10).unwrap() as u8),
            _ => Err(format!("bad char {:?}", c)),
        }).collect::<Result<_, _>>()?;
        if digits.len() != 81 { return Err(format!("expected 81 cells, got {}", digits.len())); }
        let mut grid = [[0u8; 9]; 9];
        for (i, d) in digits.into_iter().enumerate() { grid[i / 9][i % 9] = d; }
        Ok(Sudoku { grid, guesses: 0 })
    }
    fn candidates(&self, r: usize, c: usize) -> u16 {
        let mut used = 0u16;
        for i in 0..9 {
            used |= 1 << self.grid[r][i];
            used |= 1 << self.grid[i][c];
            used |= 1 << self.grid[r / 3 * 3 + i / 3][c / 3 * 3 + i % 3];
        }
        !used & 0b11_1111_1110
    }
    fn solve(&mut self) -> bool {
        let mut best: Option<(usize, usize, u16)> = None;
        for r in 0..9 {
            for c in 0..9 {
                if self.grid[r][c] != 0 { continue; }
                let cand = self.candidates(r, c);
                if cand == 0 { return false; }
                if best.map_or(true, |(_, _, b)| cand.count_ones() < b.count_ones()) { best = Some((r, c, cand)); }
            }
        }
        let Some((r, c, cand)) = best else { return true };
        for d in 1..=9u8 {
            if cand & (1 << d) != 0 {
                self.grid[r][c] = d;
                self.guesses += 1;
                if self.solve() { return true; }
            }
        }
        self.grid[r][c] = 0;
        false
    }
    fn valid(&self) -> bool {
        (0..9).all(|i| {
            let row: u16 = (0..9).map(|j| 1u16 << self.grid[i][j]).fold(0, |a, b| a | b);
            let col: u16 = (0..9).map(|j| 1u16 << self.grid[j][i]).fold(0, |a, b| a | b);
            row == 0x3fe && col == 0x3fe
        })
    }
}

impl fmt::Display for Sudoku {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (r, row) in self.grid.iter().enumerate() {
            if r % 3 == 0 && r > 0 { writeln!(f, "------+-------+------")?; }
            let parts: Vec<String> = row.chunks(3).map(|ch| ch.iter().map(|&d| if d == 0 { ".".to_string() } else { d.to_string() }).collect::<Vec<_>>().join(" ")).collect();
            writeln!(f, "{}", parts.join(" | "))?;
        }
        Ok(())
    }
}

fn main() {
    let puzzle = "
53..7....
6..195...
.98....6.
8...6...3
4..8.3..1
7...2...6
.6....28.
...419..5
....8..79";
    let mut s = Sudoku::parse(puzzle).unwrap();
    print!("{}", s);
    let filled = s.grid.iter().flatten().filter(|&&d| d != 0).count();
    println!("given: {filled}, candidates at (0,2): {:#011b}", s.candidates(0, 2));
    let solved = s.solve();
    println!("solved={} valid={} guesses={}", solved, s.valid(), s.guesses);
    print!("{s}");
    println!("{}", Sudoku::parse("12x").err().unwrap());
    println!("{:?}", Sudoku::parse("123").err());
    let mut bad = Sudoku::parse(&"12345678.........9".chars().chain(std::iter::repeat('.').take(63)).collect::<String>()).unwrap();
    println!("contradiction solvable: {}", bad.solve());
    let digits: String = s.grid[0].iter().map(|d| char::from(b'0' + d)).collect();
    println!("first row {} sum {}", digits, s.grid.iter().map(|r| r.iter().map(|&d| d as u32).sum::<u32>()).sum::<u32>());
}
