#[derive(Debug, Clone, Copy, PartialEq)]
enum Atom { Lit(char), Any }

#[derive(Debug, Clone, Copy, PartialEq)]
struct Piece { atom: Atom, star: bool }

#[derive(Debug)]
struct Regex { pieces: Vec<Piece>, anchored_start: bool, anchored_end: bool }

impl Regex {
    fn new(pat: &str) -> Result<Regex, String> {
        let mut chars: Vec<char> = pat.chars().collect();
        let anchored_start = chars.first() == Some(&'^');
        if anchored_start { chars.remove(0); }
        let anchored_end = chars.last() == Some(&'$') && !(chars.len() >= 2 && chars[chars.len() - 2] == '\\');
        if anchored_end { chars.pop(); }
        let mut pieces = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            let atom = match chars[i] {
                '.' => Atom::Any,
                '*' => return Err(format!("dangling '*' at {}", i)),
                '\\' => {
                    i += 1;
                    Atom::Lit(*chars.get(i).ok_or("trailing backslash")?)
                }
                c => Atom::Lit(c),
            };
            let star = chars.get(i + 1) == Some(&'*');
            pieces.push(Piece { atom, star });
            i += if star { 2 } else { 1 };
        }
        Ok(Regex { pieces, anchored_start, anchored_end })
    }

    fn matches_here(&self, p: &[Piece], text: &[char]) -> Option<usize> {
        match p.split_first() {
            None => if !self.anchored_end || text.is_empty() { Some(0) } else { None },
            Some((first, rest)) if first.star => {
                let mut n = 0;
                let mut best = None;
                loop {
                    if let Some(k) = self.matches_here(rest, &text[n..]) { best = Some(n + k); }
                    if n < text.len() && Self::atom_ok(first.atom, text[n]) { n += 1; } else { break; }
                }
                best
            }
            Some((first, rest)) => {
                let c = *text.first()?;
                if Self::atom_ok(first.atom, c) { self.matches_here(rest, &text[1..]).map(|k| k + 1) } else { None }
            }
        }
    }

    fn atom_ok(a: Atom, c: char) -> bool {
        match a { Atom::Any => c != '\n', Atom::Lit(l) => l == c }
    }

    fn find(&self, text: &str) -> Option<(usize, usize)> {
        let chars: Vec<char> = text.chars().collect();
        let starts = if self.anchored_start { 0..1 } else { 0..chars.len() + 1 };
        for s in starts {
            if let Some(len) = self.matches_here(&self.pieces, &chars[s..]) {
                let byte_start: usize = chars[..s].iter().map(|c| c.len_utf8()).sum();
                let byte_len: usize = chars[s..s + len].iter().map(|c| c.len_utf8()).sum();
                return Some((byte_start, byte_start + byte_len));
            }
        }
        None
    }

    fn find_all<'t>(&self, text: &'t str) -> Vec<&'t str> {
        let mut out = vec![];
        let mut offset = 0;
        while offset <= text.len() {
            match self.find(&text[offset..]) {
                Some((s, e)) => {
                    out.push(&text[offset + s..offset + e]);
                    let step = if e > s { e } else { s + text[offset + s..].chars().next().map_or(1, char::len_utf8) };
                    offset += step;
                    if self.anchored_start { break; }
                }
                None => break,
            }
        }
        out
    }
}

fn main() {
    let cases: &[(&str, &[&str])] = &[
        ("abc", &["xabcx", "ab", "abcabc"]),
        ("^ab*c$", &["ac", "abbbc", "abx", "xac"]),
        ("a.c", &["abc", "a\nc", "aXc aYc", "ac"]),
        (".*ing$", &["sing", "singing loud", "ring"]),
        ("^$", &["", "x"]),
        ("colou*r", &["color colour colouuur"]),
        ("\\.\\*", &["a.*b", "a.b"]),
        ("é.", &["café!", "résumé"]),
        ("x*", &["aaa", "xxa"]),
    ];
    for (pat, texts) in cases {
        let re = Regex::new(pat).unwrap();
        for t in texts.iter() {
            let found = re.find(t);
            let all = re.find_all(t);
            println!("{:<10} {:<24} {:<14} {:?}", format!("{:?}", pat), format!("{:?}", t),
                     found.map(|(s, e)| format!("{}..{}", s, e)).unwrap_or_else(|| "-".into()), all);
        }
    }
    for bad in ["*a", "ab\\"] {
        println!("{:?} -> {:?}", bad, Regex::new(bad).map(|r| r.pieces.len()));
    }
    println!("{:?}", Regex::new("^a.b*$").unwrap());
    let log = "ERROR disk full\nINFO started\nERROR net down\nWARN slow";
    let re = Regex::new("^ERROR .*").unwrap();
    let errors: Vec<&str> = log.lines().filter(|l| re.find(l).is_some()).collect();
    println!("{:?}", errors);
}
