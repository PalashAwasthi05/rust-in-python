// error: does not implement Unpin
fn f() -> impl std::future::Future<Output = i32> { async { 5 } }
fn is_unpin<T: Unpin>(_: &T) {}
fn main() { is_unpin(&f()); }
