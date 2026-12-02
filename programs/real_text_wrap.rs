use std::fmt::Write;

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let wlen = word.chars().count();
        let clen = cur.chars().count();
        if clen > 0 && clen + 1 + wlen > width {
            lines.push(std::mem::take(&mut cur));
        }
        if wlen > width {
            let chars: Vec<char> = word.chars().collect();
            for chunk in chars.chunks(width) {
                if !cur.is_empty() { lines.push(std::mem::take(&mut cur)); }
                cur.extend(chunk);
            }
            continue;
        }
        if !cur.is_empty() { cur.push(' '); }
        cur.push_str(word);
    }
    if !cur.is_empty() { lines.push(cur); }
    lines
}

fn justify(line: &str, width: usize) -> String {
    let words: Vec<&str> = line.split(' ').collect();
    if words.len() == 1 { return format!("{:<width$}", line); }
    let letters: usize = words.iter().map(|w| w.chars().count()).sum();
    let gaps = words.len() - 1;
    let spaces = width - letters;
    let mut out = String::with_capacity(width);
    for (i, w) in words.iter().enumerate() {
        out += w;
        if i < gaps {
            let n = spaces / gaps + usize::from(i < spaces % gaps);
            out.push_str(&" ".repeat(n));
        }
    }
    out
}

fn to_snake(s: &str) -> String {
    let mut out = String::new();
    for (i, c) in s.char_indices() {
        if c.is_uppercase() {
            if i > 0 { out.push('_'); }
            out.extend(c.to_lowercase());
        } else if c == '-' || c == ' ' { out.push('_'); } else { out.push(c); }
    }
    out
}

fn to_camel(s: &str) -> String {
    s.split(|c| c == '_' || c == '-' || c == ' ').filter(|p| !p.is_empty()).enumerate().map(|(i, p)| {
        let mut cs = p.chars();
        let first = cs.next().unwrap();
        let head: String = if i == 0 { first.to_lowercase().collect() } else { first.to_uppercase().collect() };
        head + &cs.as_str().to_lowercase()
    }).collect()
}

fn title_case(s: &str) -> String {
    s.split(' ').map(|w| {
        let mut c = w.chars();
        match c.next() { Some(f) => f.to_uppercase().chain(c.flat_map(char::to_lowercase)).collect(), None => String::new() }
    }).collect::<Vec<String>>().join(" ")
}

fn main() {
    let text = "Rust is a multi-paradigm, general-purpose programming language that emphasizes performance, type safety, and concurrency. It enforces memory safety without a garbage collector: supercalifragilisticexpialidocious!";
    for width in [20, 32] {
        println!("+{}+", "-".repeat(width));
        for line in wrap(text, width) {
            println!("|{}|", justify(&line, width));
        }
        println!("+{}+", "-".repeat(width));
    }
    let lines = wrap("Ünïcödé wörds äre wrâpped by chàracters, nöt bytes", 12);
    for l in &lines { println!("[{:^14}] [{:>14}] [{:-<14}]", l, l, l); }
    let mut report = String::new();
    for (i, l) in lines.iter().enumerate() { writeln!(report, "{:03}: {}", i + 1, l).unwrap(); }
    write!(&mut report, "total={}", lines.len()).unwrap();
    println!("{}", report);
    for s in ["parseHttpRequest", "XMLHttpRequest", "already_snake", "kebab-case-name", "ÀlaCarteMenu"] {
        println!("{:<20} snake={:<24} camel={}", s, to_snake(s), to_camel(&to_snake(s)));
    }
    println!("{}", title_case("the qUICK bROWN fox — élan vital"));
    println!("{:?}", "  padded\t\n".trim_start());
    println!("{:?}", "xxabcxx".trim_start_matches('x').trim_end_matches("xx"));
    println!("{:?}", "a,b,,c,".split(',').collect::<Vec<_>>());
    println!("{:?}", "a,b,,c,".split_terminator(',').collect::<Vec<_>>());
    println!("{:?}", "one two  three".splitn(2, ' ').collect::<Vec<_>>());
    println!("{:?}", "one two  three".rsplitn(2, ' ').collect::<Vec<_>>());
    println!("{:?}", "Mary had a little lamb".match_indices("a").map(|(i, _)| i).collect::<Vec<_>>());
    println!("{:?}", "line1\r\nline2\nline3\r\n".lines().collect::<Vec<_>>());
    println!("{:>8.3}|{:<8.2}|{:^9}|", "abcdef", "日本語テキスト", "mid");
    println!("{:*^21}", " centered ");
    println!("{:?}", "tschüß".char_indices().filter(|(_, c)| !c.is_ascii()).collect::<Vec<_>>());
}
