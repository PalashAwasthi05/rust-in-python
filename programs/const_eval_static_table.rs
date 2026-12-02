#[derive(Debug)]
struct Op { name: &'static str, code: u8, arity: usize }
impl Op { const fn new(name: &'static str, code: u8) -> Op { Op { name, code, arity: name.len() % 3 } } }
static OPS: [Op; 3] = [Op::new("add", 1), Op::new("neg", 2), Op::new("load", 3)];
const fn find(code: u8) -> usize {
    let mut i = 0;
    while i < OPS.len() { if OPS[i].code == code { return i; } i += 1; }
    usize::MAX
}
fn main() { println!("{:?} {}", OPS[find(3)], find(9) == usize::MAX); }
