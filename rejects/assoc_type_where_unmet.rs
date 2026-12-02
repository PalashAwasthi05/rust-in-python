// error: does not implement .*Debug
use std::fmt::Debug;
trait Repo {
    type Key: Ord;
    type Val where Self::Key: Debug;
    fn get(&self) -> Option<Self::Val>;
}
fn main() {}
