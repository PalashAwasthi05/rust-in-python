use std::collections::{BTreeMap, HashMap};

fn median(nums: &[i32]) -> Option<f64> {
    if nums.is_empty() {
        return None;
    }
    let mut sorted = nums.to_vec();
    sorted.sort_unstable();
    let mid = sorted.len() / 2;
    Some(if sorted.len() % 2 == 0 {
        (sorted[mid - 1] + sorted[mid]) as f64 / 2.0
    } else {
        sorted[mid] as f64
    })
}

fn mode(nums: &[i32]) -> Option<i32> {
    let mut counts = HashMap::new();
    for &n in nums {
        *counts.entry(n).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
        .map(|(n, _)| n)
}

fn pig_latin(word: &str) -> String {
    let mut chars = word.chars();
    let first = match chars.next() {
        Some(c) => c,
        None => return String::new(),
    };
    if "aeiouAEIOU".contains(first) {
        format!("{word}-hay")
    } else {
        format!("{}-{}ay", chars.as_str(), first.to_ascii_lowercase())
    }
}

#[derive(Default)]
struct Company {
    departments: BTreeMap<String, Vec<String>>,
}

impl Company {
    fn execute(&mut self, command: &str) -> Result<String, String> {
        let words: Vec<&str> = command.split_whitespace().collect();
        match words.as_slice() {
            ["Add", name, "to", dept] => {
                self.departments.entry(dept.to_string()).or_default().push(name.to_string());
                Ok(format!("added {name} to {dept}"))
            }
            ["Remove", name, "from", dept] => {
                let list = self.departments.get_mut(*dept).ok_or(format!("no department {dept}"))?;
                let pos = list.iter().position(|n| n == name).ok_or_else(|| format!("{name} not in {dept}"))?;
                list.remove(pos);
                if list.is_empty() {
                    self.departments.remove(*dept);
                }
                Ok(format!("removed {name}"))
            }
            ["List", dept] => {
                let mut people = self.departments.get(*dept).cloned().unwrap_or_default();
                people.sort();
                Ok(format!("{dept}: {}", people.join(", ")))
            }
            ["List"] => {
                let mut lines = Vec::new();
                for (dept, people) in &self.departments {
                    let mut sorted = people.clone();
                    sorted.sort_by_key(|p| p.to_lowercase());
                    lines.push(format!("{dept} ({}): {sorted:?}", sorted.len()));
                }
                Ok(lines.join("\n"))
            }
            [] => Err("empty command".into()),
            other => Err(format!("unknown command: {:?}", other)),
        }
    }
}

fn main() {
    let data = [3, 7, 1, 7, 9, 2, 3, 7, 4, 3, 10];
    println!("median {:?} mode {:?}", median(&data), mode(&data));
    println!("median {:?} mode {:?}", median(&data[..4]), mode(&[]));
    let mean = data.iter().sum::<i32>() as f64 / data.len() as f64;
    println!("mean {mean:.3}");
    let sentence = "first apple banana Orange quick brown fox";
    let latin: Vec<String> = sentence.split(' ').map(pig_latin).collect();
    println!("{}", latin.join(" "));
    println!("{:?}", pig_latin(""));
    let mut company = Company::default();
    let commands = [
        "Add Sally to Engineering",
        "Add Amir to Sales",
        "Add bob to Engineering",
        "Add Zed to Engineering",
        "Add Carol to Sales",
        "List Engineering",
        "Remove Amir from Sales",
        "Remove Nobody from Sales",
        "Remove Carol from Marketing",
        "Fire everyone",
        "",
        "Add Dana to Marketing",
        "Remove Carol from Sales",
        "List",
    ];
    for cmd in commands {
        match company.execute(cmd) {
            Ok(msg) => println!("ok: {msg}"),
            Err(e) => println!("error: {e}"),
        }
    }
    let text = "hello world wonderful world hello there world";
    let mut freq: HashMap<&str, usize> = HashMap::new();
    for w in text.split_whitespace() {
        *freq.entry(w).or_default() += 1;
    }
    let mut pairs: Vec<_> = freq.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{:?}", pairs);
    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 50;
    }
    let third: &i32 = &v[2];
    println!("third {third} get(9) {:?}", v.get(9));
    let mut s = String::from("foo");
    s.push_str("bar");
    s.push('!');
    let s2 = s.clone() + "-" + &"baz".to_uppercase();
    println!("{s2} {}", &s2[0..3]);
    for c in "Зд".chars() {
        print!("{c} ");
    }
    for b in "Зд".bytes() {
        print!("{b} ");
    }
    println!();
}
