// error: cannot borrow 'x' while 'x' is mutably borrowed
struct Guard<'a>(&'a mut i32);

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        *self.0 += 1;
    }
}

fn consume(_guard: Guard) {}

fn main() {
    let mut x = 0;
    let moved = std::env::args().count() > 5;
    {
        let guard = Guard(&mut x);
        if moved {
            consume(guard);
        }
        println!("{}", x);
    }
}
