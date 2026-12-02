use std::mem::MaybeUninit;
struct MyVec<T> { buf: Box<[MaybeUninit<T>]>, len: usize }
impl<T> MyVec<T> {
    fn with_capacity(cap: usize) -> Self {
        let mut v = Vec::with_capacity(cap);
        for _ in 0..cap { v.push(MaybeUninit::uninit()); }
        MyVec { buf: v.into_boxed_slice(), len: 0 }
    }
    fn push(&mut self, x: T) {
        if self.len == self.buf.len() {
            let mut nb: Vec<MaybeUninit<T>> = Vec::with_capacity(self.buf.len() * 2 + 1);
            for _ in 0..self.buf.len() * 2 + 1 { nb.push(MaybeUninit::uninit()); }
            let mut nb = nb.into_boxed_slice();
            unsafe { std::ptr::copy_nonoverlapping(self.buf.as_ptr(), nb.as_mut_ptr(), self.len); }
            self.buf = nb;
        }
        self.buf[self.len].write(x);
        self.len += 1;
    }
    fn get(&self, i: usize) -> Option<&T> {
        if i < self.len { Some(unsafe { self.buf[i].assume_init_ref() }) } else { None }
    }
    fn pop(&mut self) -> Option<T> {
        if self.len == 0 { return None; }
        self.len -= 1;
        Some(unsafe { self.buf[self.len].assume_init_read() })
    }
}
impl<T> Drop for MyVec<T> {
    fn drop(&mut self) { for i in 0..self.len { unsafe { self.buf[i].assume_init_drop(); } } }
}
struct Noisy(i32);
impl Drop for Noisy { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let mut v = MyVec::with_capacity(1);
    for i in 0..5 { v.push(Noisy(i)); }
    println!("{}", v.get(3).unwrap().0);
    let p = v.pop().unwrap();
    println!("popped {}", p.0);
    println!("{:?}", v.get(9).is_none());
}
