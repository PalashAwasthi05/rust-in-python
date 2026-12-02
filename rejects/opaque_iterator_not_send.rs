// error: cannot be sent between threads safely|does not implement Send
use std::rc::Rc;
fn items() -> impl Iterator<Item = Rc<i32>> { vec![Rc::new(1)].into_iter() }
fn is_send<T: Send>(_: &T) {}
fn main() { is_send(&items()); }
