// error: expected
use std::future::{IntoFuture, Ready};
struct Request;
impl IntoFuture for Request {
    type Output = String;
    type IntoFuture = Ready<u8>;
    fn into_future(self) -> Ready<u8> { std::future::ready(1) }
}
fn main() {}
