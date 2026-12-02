fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let wlen = word.chars().count();
        let clen = current.chars().count();
        if clen > 0 && clen + 1 + wlen > width {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn justify(line: &str, width: usize) -> String {
    let words: Vec<&str> = line.split(' ').collect();
    if words.len() == 1 {
        return format!("{:<width$}", line);
    }
    let letters: usize = words.iter().map(|w| w.chars().count()).sum();
    let gaps = words.len() - 1;
    let spaces = width.saturating_sub(letters);
    let (base, extra) = (spaces / gaps, spaces % gaps);
    let mut out = String::with_capacity(width);
    for (i, w) in words.iter().enumerate() {
        out += w;
        if i < gaps {
            out.extend(std::iter::repeat(' ').take(base + usize::from(i < extra)));
        }
    }
    out
}

fn caesar(s: &str, shift: u8) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' => (((c as u8 - b'a' + shift) % 26) + b'a') as char,
            'A'..='Z' => (((c as u8 - b'A' + shift) % 26) + b'A') as char,
            _ => c,
        })
        .collect()
}

fn is_palindrome(s: &str) -> bool {
    let cleaned: Vec<char> = s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
    cleaned.iter().eq(cleaned.iter().rev())
}

fn run_length(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let mut n = 1;
        while chars.next_if_eq(&c).is_some() {
            n += 1;
        }
        if n > 1 {
            out.push_str(&n.to_string());
        }
        out.push(c);
    }
    out
}

fn main() {
    let text = "The quick brown fox jumps over the lazy dog. Pack my box with five dozen liquor jugs! \
                Sphinx of black quartz, judge my vow. Ünïcödé wörds count by chars, not bytes.";
    for width in [24, 40] {
        println!("width {width}:");
        let lines = wrap(text, width);
        let last = lines.len() - 1;
        for (i, line) in lines.iter().enumerate() {
            let shown = if i == last { line.clone() } else { justify(line, width) };
            println!("|{shown}|{}", if shown.chars().count() == width { "" } else { " <" });
        }
    }
    println!("{}", caesar("Hello, World! xyz", 3));
    println!("{}", caesar(&caesar("Round Trip", 13), 13));
    for s in ["A man, a plan, a canal: Panama", "No 'x' in Nixon", "Rust", "Ésope reste ici et se repose"] {
        println!("{s:?} palindrome? {}", is_palindrome(s));
    }
    println!("{}", run_length("aaabccddddde"));
    println!("{}", run_length("ééé ñ"));
    let s = "héllo wörld";
    println!("{:?}", s.char_indices().filter(|(_, c)| !c.is_ascii()).collect::<Vec<_>>());
    println!("{:?} {:?}", s.find('w'), s.rfind(char::is_whitespace));
    println!("{}", s.split(' ').map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default() }).collect::<Vec<_>>().join(" "));
    println!("{:?}", "  lots   of   space ".split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>());
    println!("{:?}", "a=1;b=2;;c=3".split(';').map(|kv| kv.split_once('=')).collect::<Vec<_>>());
    println!("{:?}", "Mississippi".matches("ss").count());
    println!("{:?}", "one two three".rsplitn(2, ' ').collect::<Vec<_>>());
    println!("{:?}", "tic-tac-toe".splitn(2, '-').collect::<Vec<_>>());
    println!("{} {}", "Hello".eq_ignore_ascii_case("hELLO"), "straße".to_uppercase());
    println!("{:?}", "line one\r\nline two\n\nline four".lines().collect::<Vec<_>>());
    println!("{:>12}|{:^12}|{:<12}|", "äöü", "中文", "x");
    println!("{:?}", "abc".bytes().rev().map(|b| b as char).collect::<String>());
    let mut owned = String::from("hello");
    owned.insert(0, '¡');
    owned.insert_str(owned.len(), "!");
    println!("{owned} {} {:?} {:?}", owned.len(), owned.pop(), owned.remove(0));
    owned.truncate(3);
    owned.retain(|c| c != 'e');
    println!("{owned:?} {}", owned.capacity() >= owned.len());
}
