// error: cannot be implemented for this type; the type has a destructor
#[derive(Clone, Copy)] struct S; impl Drop for S { fn drop(&mut self) {} } fn main() {}
