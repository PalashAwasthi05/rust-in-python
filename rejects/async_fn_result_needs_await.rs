// error: expected u32, found impl
async fn value() -> u32 { 1 }

async fn run() -> u32 {
    let n: u32 = value();
    n + 1
}

fn main() {
    let _ = run();
}
