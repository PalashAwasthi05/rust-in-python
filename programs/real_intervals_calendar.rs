use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Time { h: u8, m: u8 }

impl FromStr for Time {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let (h, m) = s.split_once(':').ok_or_else(|| format!("missing ':' in {s:?}"))?;
        let h: u8 = h.parse().map_err(|e| format!("hour {h:?}: {e}"))?;
        let m: u8 = m.parse().map_err(|e| format!("minute {m:?}: {e}"))?;
        if h > 23 || m > 59 { return Err(format!("out of range: {s}")); }
        Ok(Time { h, m })
    }
}
impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{:02}:{:02}", self.h, self.m) }
}
impl Time {
    fn minutes(self) -> u32 { self.h as u32 * 60 + self.m as u32 }
    fn from_minutes(m: u32) -> Time { Time { h: (m / 60) as u8, m: (m % 60) as u8 } }
}

fn merge(mut v: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
    v.sort_unstable();
    let mut out: Vec<(u32, u32)> = Vec::new();
    for (s, e) in v {
        match out.last_mut() {
            Some(last) if s <= last.1 => last.1 = last.1.max(e),
            _ => out.push((s, e)),
        }
    }
    out
}

fn free_slots(busy: &[(u32, u32)], day: (u32, u32), min_len: u32) -> Vec<(u32, u32)> {
    let mut slots = vec![];
    let mut cursor = day.0;
    for &(s, e) in busy {
        if s > cursor && s - cursor >= min_len { slots.push((cursor, s.min(day.1))); }
        cursor = cursor.max(e);
    }
    if day.1 > cursor && day.1 - cursor >= min_len { slots.push((cursor, day.1)); }
    slots
}

fn day_of_week(y: i32, m: u32, d: u32) -> &'static str {
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    let idx = (y + y / 4 - y / 100 + y / 400 + t[(m - 1) as usize] + d as i32).rem_euclid(7);
    ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][idx as usize]
}

fn is_leap(y: i32) -> bool { y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) }

fn days_in_month(y: i32, m: u32) -> u32 {
    match m { 1 | 3 | 5 | 7 | 8 | 10 | 12 => 31, 4 | 6 | 9 | 11 => 30, 2 if is_leap(y) => 29, 2 => 28, _ => panic!("bad month {m}") }
}

fn main() {
    let meetings = "09:00-10:30, 10:15-11:00, 13:00-13:30, 12:45-13:10, 15:00-16:00, 15:30-15:45, 17:30-18:00";
    let parsed: Result<Vec<(Time, Time)>, String> = meetings.split(", ").map(|r| {
        let (a, b) = r.split_once('-').unwrap();
        Ok((a.parse()?, b.parse()?))
    }).collect();
    let parsed = parsed.unwrap();
    let merged = merge(parsed.iter().map(|(a, b)| (a.minutes(), b.minutes())).collect());
    let show = |v: &[(u32, u32)]| v.iter().map(|&(s, e)| format!("{}-{}", Time::from_minutes(s), Time::from_minutes(e))).collect::<Vec<_>>().join(" ");
    println!("merged: {}", show(&merged));
    let busy: u32 = merged.iter().map(|(s, e)| e - s).sum();
    println!("busy {}h{:02}m", busy / 60, busy % 60);
    let free = free_slots(&merged, ("08:00".parse::<Time>().unwrap().minutes(), "18:00".parse::<Time>().unwrap().minutes()), 30);
    println!("free>=30m: {}", show(&free));
    for bad in ["25:00", "12:60", "noon", "7:5", "12:-1", ":30"] { println!("{bad:>6} -> {:?}", bad.parse::<Time>()); }
    let mut times: Vec<Time> = parsed.iter().map(|p| p.1).collect();
    times.sort();
    times.dedup();
    println!("{}", times.iter().map(Time::to_string).collect::<Vec<_>>().join(","));
    println!("{:?}", times.iter().max());
    for (y, m, d) in [(2024, 2, 29), (2000, 1, 1), (1999, 12, 31), (2026, 12, 1), (1970, 1, 1)] {
        println!("{y:04}-{m:02}-{d:02} is {} (leap {}, {} days in month)", day_of_week(y, m, d), is_leap(y), days_in_month(y, m));
    }
    let year = 2025;
    let mut cal = String::new();
    let first = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"].iter().position(|&d| d == day_of_week(year, 2, 1)).unwrap();
    cal += "Su Mo Tu We Th Fr Sa\n";
    cal += &"   ".repeat(first);
    for d in 1..=days_in_month(year, 2) {
        cal += &format!("{:>2}", d);
        cal.push(if (first + d as usize) % 7 == 0 { '\n' } else { ' ' });
    }
    println!("{}", cal.trim_end());
    let r = std::panic::catch_unwind(|| days_in_month(2020, 13));
    println!("{}", r.is_err());
}
