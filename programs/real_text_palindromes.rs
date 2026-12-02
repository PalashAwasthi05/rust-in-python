fn normalize(s: &str) -> Vec<char> {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn is_palindrome(s: &str) -> bool {
    let v = normalize(s);
    v.iter().eq(v.iter().rev())
}

fn longest_palindrome(s: &str) -> &str {
    let idx: Vec<(usize, char)> = s.char_indices().collect();
    let n = idx.len();
    let (mut best_lo, mut best_hi) = (0, 0);
    for center in 0..2 * n {
        let (mut lo, mut hi) = (center / 2, center / 2 + center % 2);
        while hi < n && lo < n && idx[lo].1 == idx[hi].1 {
            if hi + 1 - lo > best_hi - best_lo { best_lo = lo; best_hi = hi + 1; }
            if lo == 0 { break; }
            lo -= 1;
            hi += 1;
        }
    }
    if best_hi == 0 { return ""; }
    let start = idx[best_lo].0;
    let end = idx.get(best_hi).map_or(s.len(), |&(i, _)| i);
    &s[start..end]
}

fn reverse_words(s: &str) -> String {
    s.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}

fn naive_reverse(s: &str) -> String { s.chars().rev().collect() }

fn main() {
    let samples = [
        "A man, a plan, a canal: Panama",
        "No 'x' in Nixon",
        "Was it a car or a cat I saw?",
        "Ésope reste ici et se repose",
        "hello",
        "",
        "Ὅμηρος",
        "ΣΑΣ σας",
    ];
    for s in samples {
        println!("{:<32} palindrome={:<5} chars={:>2} bytes={:>2}", format!("{s:?}"), is_palindrome(s), s.chars().count(), s.len());
    }
    for s in ["babad", "cbbd", "forgeeksskeegfor", "αβγβα!", "x", "", "日本日本本日"] {
        println!("longest in {:?}: {:?}", s, longest_palindrome(s));
    }
    println!("{}", reverse_words("  the sky   is blue "));
    for s in ["hello", "naïve café", "ab\u{301}c", "🦀 rust 🐍", "ᾈ"] {
        let r = naive_reverse(s);
        println!("{s} -> {r} ({} -> {} bytes, first char {:?}, last {:?})", s.len(), r.len(), r.chars().next(), r.chars().last());
    }
    let word = "Straße";
    println!("{} {} {} {}", word.to_uppercase(), word.to_lowercase(), word.len(), word.to_uppercase().len());
    println!("{:?}", "İstanbul".to_lowercase());
    println!("{:?}", "ǅungla".chars().map(|c| (c.is_uppercase(), c.is_lowercase())).collect::<Vec<_>>());
    println!("{:?}", 'ß'.to_uppercase().collect::<String>());
    println!("{:?}", 'ﬃ'.to_uppercase().to_string());
    println!("{}", 'Σ'.to_lowercase());
    println!("{:?}", "ὈΔΥΣΣΕΎΣ".to_lowercase());
    let positions: Vec<(usize, char)> = "aé😀b".char_indices().collect();
    println!("{:?}", positions);
    println!("{:?}", "aé😀b".char_indices().rev().map(|(i, c)| (i, c.len_utf8(), c.len_utf16())).collect::<Vec<_>>());
    let s = "racecar";
    let mid = s.len() / 2;
    let (l, r) = s.split_at(mid);
    println!("{l}|{r} {}", l.chars().rev().eq(r.chars().skip(1)));
    println!("{:?}", s.is_char_boundary(3));
    println!("{:?}", "héllo".is_char_boundary(2));
}
