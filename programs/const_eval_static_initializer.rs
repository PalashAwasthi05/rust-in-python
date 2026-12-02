struct Config { name: &'static str, level: u32 }
impl Config { const fn new(name: &'static str) -> Self { Config { name, level: name.len() as u32 } } }
static CFG: Config = Config::new("release");
static mut COUNTER: u32 = 0;
fn bump() -> u32 { unsafe { COUNTER += 1; COUNTER } }
fn main() {
    bump(); bump();
    println!("{} {} {}", CFG.name, CFG.level, bump());
}
