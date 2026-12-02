#[derive(Debug)]
struct Stats { calls: u32, total: u64 }
static mut STATS: Stats = Stats { calls: 0, total: 0 };
fn record(v: u64) { unsafe { STATS.calls += 1; STATS.total += v; } }
fn main() {
    for v in [3, 4, 5] { record(v); }
    let s = unsafe { &*std::ptr::addr_of!(STATS) };
    println!("{:?}", s);
}
