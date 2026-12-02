fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

fn inline(text: &str) -> String {
    let text = escape(text);
    let mut out = String::new();
    let mut rest = text.as_str();
    let markers = [("**", "strong"), ("*", "em"), ("`", "code")];
    'outer: while !rest.is_empty() {
        for (m, tag) in markers.iter() {
            if let Some(after) = rest.strip_prefix(m) {
                if let Some(end) = after.find(m) {
                    out.push_str(&format!("<{tag}>{}</{tag}>", &after[..end]));
                    rest = &after[end + m.len()..];
                    continue 'outer;
                }
            }
        }
        if rest.starts_with('[') {
            if let Some(close) = rest.find("](") {
                if let Some(paren) = rest[close..].find(')') {
                    let label = &rest[1..close];
                    let url = &rest[close + 2..close + paren];
                    out += &format!("<a href=\"{}\">{}</a>", url, label);
                    rest = &rest[close + paren + 1..];
                    continue;
                }
            }
        }
        let mut chars = rest.chars();
        out.push(chars.next().unwrap());
        rest = chars.as_str();
    }
    out
}

#[derive(PartialEq, Clone, Copy, Debug)]
enum Block { None, Para, Ul, Ol, Code }

fn convert(md: &str) -> String {
    let mut html = Vec::new();
    let mut state = Block::None;
    let mut para: Vec<String> = Vec::new();
    let close = |state: Block, html: &mut Vec<String>, para: &mut Vec<String>| {
        match state {
            Block::Para => html.push(format!("<p>{}</p>", para.join(" "))),
            Block::Ul => html.push("</ul>".to_string()),
            Block::Ol => html.push("</ol>".to_string()),
            Block::Code => html.push("</code></pre>".to_string()),
            Block::None => {}
        }
        para.clear();
    };
    for line in md.lines() {
        if state == Block::Code {
            if line.trim_start().starts_with("```") {
                close(state, &mut html, &mut para);
                state = Block::None;
            } else {
                html.push(escape(line));
            }
            continue;
        }
        let trimmed = line.trim();
        if let Some(lang) = trimmed.strip_prefix("```") {
            close(state, &mut html, &mut para);
            state = Block::Code;
            html.push(if lang.is_empty() { "<pre><code>".into() } else { format!("<pre><code class=\"language-{lang}\">") });
        } else if trimmed.is_empty() {
            close(state, &mut html, &mut para);
            state = Block::None;
        } else if trimmed.starts_with('#') {
            close(state, &mut html, &mut para);
            state = Block::None;
            let level = trimmed.chars().take_while(|&c| c == '#').count().min(6);
            html.push(format!("<h{0}>{1}</h{0}>", level, inline(trimmed[level..].trim())));
        } else if let Some(item) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            if state != Block::Ul { close(state, &mut html, &mut para); html.push("<ul>".into()); state = Block::Ul; }
            html.push(format!("  <li>{}</li>", inline(item)));
        } else if let Some((num, item)) = trimmed.split_once(". ").filter(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
            if state != Block::Ol {
                close(state, &mut html, &mut para);
                html.push(if num == "1" { "<ol>".into() } else { format!("<ol start=\"{}\">", num) });
                state = Block::Ol;
            }
            html.push(format!("  <li>{}</li>", inline(item)));
        } else if trimmed == "---" {
            close(state, &mut html, &mut para);
            state = Block::None;
            html.push("<hr/>".into());
        } else {
            if state != Block::Para { close(state, &mut html, &mut para); state = Block::Para; }
            para.push(inline(trimmed));
        }
    }
    close(state, &mut html, &mut para);
    html.join("\n")
}

const DOC: &str = r#"# Release *notes* v2

This release has **big** changes & a few <small> fixes.
See [the docs](https://example.com/docs?a=1&b=2) for `details`.

## Highlights
- Faster **parser**
- New `--fast` flag
* Unicode: héllo → ✓

3. third
4. fourth item with *emphasis*
---
```rust
fn main() { println!("<hi>"); }
```
####### too deep
Trailing paragraph
continues here."#;

fn main() {
    let html = convert(DOC);
    println!("{}", html);
    println!("---- stats ----");
    let tags = html.matches('<').count();
    println!("lines={} tags~{} bytes={} chars={}", html.lines().count(), tags, html.len(), html.chars().count());
    println!("{}", inline("**unclosed and *a* [x](y)"));
}
