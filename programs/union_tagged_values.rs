#[derive(Clone, Copy)]
#[repr(C)]
union Payload { i: i64, f: f64, b: bool }
#[derive(Clone, Copy)]
enum Tag { Int, Float, Bool }
struct Tagged { tag: Tag, payload: Payload }
impl Tagged {
    fn show(&self) -> String {
        unsafe {
            match self.tag {
                Tag::Int => format!("int {}", self.payload.i),
                Tag::Float => format!("float {}", self.payload.f),
                Tag::Bool => format!("bool {}", self.payload.b),
            }
        }
    }
}
fn main() {
    let vals = [
        Tagged { tag: Tag::Int, payload: Payload { i: -7 } },
        Tagged { tag: Tag::Float, payload: Payload { f: 0.5 } },
        Tagged { tag: Tag::Bool, payload: Payload { b: true } },
    ];
    for v in &vals { println!("{}", v.show()); }
    let p = Payload { f: 1.0 };
    println!("{:#x}", unsafe { p.i });
    println!("{}", std::mem::size_of::<Payload>());
}
