# Rust in Python

I heard Rust had a steep learning curve, so I put Python underneath it.

This is a Rust interpreter written entirely in Python. It tokenizes, parses, type-checks, borrow-checks, and runs Rust using only the Python standard library. It also ships a standard library, mostly written in Rust and running on the interpreter, with Python underneath for the parts that touch the machine. Python is now checking my borrowing habits. This seemed funnier before it started saying no.

## Run it

Use Python 3.10 or newer.

```sh
python3 rust_in_python.py --demo
python3 rust_in_python.py hello.rs
```

Save this as `hello.rs` to make the second command earn its keep.

```rust
fn main() {
    let mut total = 0;
    for n in 1..=5 {
        total += n;
    }
    println!("I borrowed {total} integers.");
}
```

It prints `I borrowed 15 integers.` The loan was unsecured.

## What runs

- Functions and recursion, including destructured function and closure parameters
- Typed bindings, deferred initialization in `let` patterns, mutability, and block expressions
- Conditionals, labeled loops and blocks, integer ranges, and value-producing `break`
- Named, tuple, and unit structs, plus enums with payloads
- Struct update syntax with partial moves from the base value
- Tuples with positional fields, annotations, destructuring, and partial moves
- Destructuring assignment for tuples, arrays, and structs, including ignored fields and initialization of existing bindings
- Field access and mutation, destructuring, `if let`, `while let`, `let-else`, and Rust 2024 let chains
- Exhaustive `match` with nested patterns, alternatives, integer ranges, and guards
- Shared and mutable pattern bindings, explicit `ref` and `ref mut`, and reference patterns
- `@` bindings on ranges and structural subpatterns
- Move and initialization checks across branches and loop iterations
- Partial moves, assignment after a move, and selected `Clone`, `Copy`, and `Debug` derives
- Shared and mutable references to locals, fields, and temporaries
- Borrow checks through last use, including aliases, reborrows, and function arguments
- Disjoint field reborrows through references selected by control flow
- Same-block reference reassignment and deferred initialization of reference bindings
- Reassigned references, `Option<&T>` locals, and `split_at_mut` halves tracked flow by flow, so each holds only the borrow it was last given
- Borrows stored in containers, like `refs.push(&mut x)` or a `HashMap<&str, _>` key, held for as long as the container is used
- Borrows stored in tuples, arrays, `Some(&mut x)`, and the program's own structs and enums with reference fields, held for as long as the local holding them is used, including when it is passed on or returned
- Calls like `Option<&T>::copied` and `cloned` that strip a borrowed reference end that borrow, so `peekable.peek().copied()` leaves the iterator free
- Borrows held by standard library values: `MutexGuard`, `RwLock` guards, `Ref`, and `RefMut` borrow their lock or cell, the entry API's `Entry` and the references it returns borrow the map, and iterators like `drain`, `chars`, `lines`, `split`, `keys`, and `peekable` adapters borrow their source, whether held in locals, struct fields, or assigned later
- Values with drop glue that hold a borrow, like a lock guard or a struct with a `Drop` impl, use that borrow when their scope ends unless they were moved away on every path, so one moved on only some paths still holds its borrow until scope end
- References returned by closures borrow what the closure captured, so `let get = || &v[0]; let r = get(); v.push(1);` is rejected while `r` lives, and an `FnMut` closure returning `&mut` into a capture is rejected
- Writing through an owned `DerefMut` pointer like a `MutexGuard` or a user smart pointer needs a mutable binding
- Temporaries dropped at the end of a statement while a later-used reference still borrows them, like `let s = vec![1].iter().max().unwrap();` or `let r = &String::from("x").as_str();`, are rejected, while `let r = &String::from("x");` extends the temporary
- References destructured from a tuple built in the same `let`, like `let (a, b) = (&mut x, &mut y);`, each hold only their own element's borrow
- Struct results tied to named lifetimes, like `fn parse<'a>(s: &'a str) -> Token<'a>` or `-> Self` in `impl<'a> Cursor<'a>`, keep those inputs borrowed while the struct is used
- A borrow that flows into a returned reference stays live on every path from where it was taken, so NLL problem case #3 is rejected as rustc rejects it
- `Pin::new` requires an `Unpin` target, so async blocks, `async fn` futures, types holding `PhantomPinned`, and generic parameters without an `Unpin` bound need `Box::pin` or `pin!`
- `std::env::set_var` and `remove_var` require an `unsafe` block in edition 2024
- `'static` bounds on type parameters, so `thread::spawn` rejects closures that borrow or move references to locals while `thread::scope` accepts them
- Calls to `unsafe fn` checked for an enclosing `unsafe` block or function
- Immutable `'static` references in records, tuples, arrays, and supported generic values
- Reference returns, lifetime elision, named lifetime bounds, and immutable `'static` references
- Generic functions, structs, and enums with inferred and explicit type arguments, associated-type constraints, and argument-position `impl Trait`
- Opaque owned return types in free functions, inherent methods, and trait methods (each impl with its own type, defaults included) with `-> impl Trait` and associated-type bindings, settled before integer literals fall back, so `-> impl Iterator<Item = u32> { (0..).step_by(2) }` works
- Binary operators on untyped closure parameters, like `|a, b| a + b`, pick their operator once a call fixes the operand types, so the same shape adds `String` and `&str` or numbers
- `extern crate std;`, `core`, and `alloc`, and `&&T` coercing to `&dyn Trait` by unsizing `&T`; a type with both `Copy` and `Drop` is rejected
- Type aliases in type positions, including lifetime, type, and const parameters, and in expression paths with their type arguments, as in `IntWrapper::new()`, `Grid::<u8>::with_capacity(2)`, `Parsed::<i8>::Ok(1)`, and `NonZeroU8::MAX`
- Associated-type declarations with bounds, bindings, and where clauses, such as `type Iter: Iterator<Item = u32>`, checked against each impl and used to normalize projections like `<T::Iter as Iterator>::Item`, plus paths through projections like `Self::Elem::default()` and `M::U::SYMBOL`
- Inference that settles open type arguments on the only impl that can match, so `Cursor::new(Vec::new())` writes bytes and `io::copy(&mut r, &mut Vec::new())` copies them, closure arguments checked after the other arguments as rustc does, and projections like `F::Err` settled once `parse` knows `F`. Impl selection skips candidates whose parameter bounds fail, so `let (a, b): (Vec<_>, Vec<_>) = pairs.unzip()` settles on `Extend<T>`
- Integer and float literal fallback as in rustc: an unconstrained literal becomes `i32` or `f64` even when an extra impl such as `Mul<Duration> for u32` exists, a literal compared with a user type takes the one numeric type with a matching `PartialEq` impl, and calling an inherent method like `pow` or `sqrt` on a still-ambiguous literal is rejected (E0689)
- Coherence checks: the orphan rule (E0117), uncovered type parameters in foreign-trait impls (E0210), and overlapping impls (E0119), where an impl like `impl<X: Local> T for Vec<X>` does not overlap `impl T for Vec<String>` when the concrete type fails a bound no other crate can add
- `?` converting errors into a generic error type through its `E: From<Source>` bound
- rustc's deny-by-default `arithmetic_overflow` and `unconditional_panic` lints for literal operands, `MIN` and `MAX` constants, and immutable locals initialized from them, such as `let a: u8 = 255; a + 1`, `-i32::MIN`, and `i32::MIN / -1`
- Fully qualified paths with generic trait arguments, as in `<N as Convert<String>>::convert(&n)`, `Convert::<bool>::convert(&n)`, and `<u8 as Into<u32>>::into`, and `Self::Variant` in impl constants and bodies
- Implicit `Sized` bounds on type parameters, trait upcasting for `Rc` and `Arc` trait objects, `dyn for<'a> Fn` objects, const parameter defaults, and `#[repr(inttype)]` required for explicit discriminants on enums with payloads
- Built-in trait bounds for copying, cloning, formatting, comparing, and constructing defaults
- User-defined traits, supertraits, inherent and trait `impl` blocks, default methods, and associated items
- Const generic parameters and fixed-size arrays with length inference, indexing, repeat literals, and patterns
- `const fn` evaluated at compile time with recursion, loops, mutable locals, early return, `match`, and struct, array, and tuple values, in const items, statics, array lengths, const generic arguments, and inline const blocks
- `const fn` methods and associated functions (`Self::new`, `Type::<N>::new`, chained `.push(3)` calls on generic impls), tuple-struct and enum constructors including `Some` and `None`, `match` and `if let` on enums, slice patterns like `[a, .., b]`, shared and `&mut` reference parameters, `&[T]` and `&str` arguments with `len`, `as_bytes`, and byte indexing, `char` and integer methods, enum discriminant casts, and const generic arguments inferred from array lengths, all evaluated at compile time so their results size arrays and fill const generic arguments and their panics and overflows are compile errors
- `const _: () = assert!(...);` items, checked at compile time
- Immutable scalar `static` items with shared borrows and macro-expanded initializers, and statics initialized by `const fn` calls
- `static mut` items read and written in `unsafe` code, including through `&raw mut`, `addr_of_mut!`, and raw pointers into their arrays and fields
- Borrowed slices, array-to-slice coercion, range indexing, and patterns on dereferenced slices
- `Vec<T>`, `vec!`, indexing, slice views, and basic vector mutation
- Destructuring `for` loops over ranges, arrays, vectors, borrowed slices, `Option`, and `Result`
- Collection iterators with `iter`, `iter_mut`, `into_iter`, `rev`, and lazy `map` with closures
- Iterator `collect` into `Vec` and `String`, plus `count` and checked integer `sum`
- Declarative `macro_rules!` with multiple arms, fragment forwarding, repetitions, and matcher follow-set checks
- Built-in `concat!` and `stringify!` with literal text and token spacing
- Source-location macros `file!`, `line!`, `column!`, and `module_path!`, plus `include_str!` and `include_bytes!`
- Shared, mutable, and boxed `dyn` objects with dynamic dispatch, associated-type bindings, supertrait upcasts, and consuming `Box<Self>` receivers
- Generic associated types with specialized and higher-ranked equality constraints
- Const expressions evaluated at specialization
- Definition-site macro bindings and labels, plus a rustc host for compiled procedural macros
- Cargo projects: `Cargo.toml` manifests with `src/main.rs`, `src/lib.rs`, `src/bin`, `[[bin]]`, path dependencies with their own editions, `[features]` driving `cfg(feature = "...")`, workspaces, and procedural macro crates with `#[proc_macro_derive]` (including helper attributes), `#[proc_macro]`, and `#[proc_macro_attribute]`
- `#[test]` functions, `#[cfg(test)]` modules, `#[should_panic(expected = ...)]`, `#[ignore]`, tests returning `Result`, and integration tests in `tests/`, reported in libtest's format
- Inline and file-backed modules, grouped and glob imports, re-exports, and module visibility
- Unicode and raw identifiers, NFC normalization, and edition-aware raw lifetimes
- Prelude `Option` and `Result`, `?` propagation, and selected assertion and matching macros
- Program termination with `Result`, `ExitCode`, custom `Termination` implementations, `process::exit`, and `process::abort`
- Panics caught with `panic::catch_unwind`, rethrown with `resume_unwind` or raised with `panic_any`, whose `Box<dyn Any + Send>` payload downcasts to `&str`, `String`, or the value given, and custom panic hooks
- Function pointers, indirect calls, and closures with shared, mutable, and explicit move captures, including references
- Signed and unsigned integer widths, inferred numeric bindings, casts and ranges, Unicode `char`, raw strings, byte strings, `bool`, and `()`
- Owned `String` values with concatenation and UTF-8-aware lengths and mutation
- String searches with character and shared string patterns and UTF-8 byte offsets
- Slice searches, prefix and suffix checks, reversal, and swapping on arrays, vectors, and borrowed views
- Borrowed strings with lifetime checking, UTF-8 substring views, and `chars` and `bytes` iterators
- Bitwise operators, checked shift counts, and integer casts in const expressions
- `f32` and `f64` arithmetic, comparisons, casts, and selected float methods
- `format!`, printing macros, named and positional arguments, and numeric width and precision
- `Fn`, `FnMut`, and `FnOnce` bounds, `impl Fn` arguments and returns, `Box<dyn Fn>`, and paths like `String::from` or `Some` passed as functions
- Generic traits with defaulted parameters, such as `Add<Rhs = Self>` and `From<T>`, matched on their arguments
- Operator overloading through `std::ops` for arithmetic, bitwise, unary, compound assignment, `Index`, and `IndexMut`
- User `Display`, `Debug`, `Clone`, `Default`, `PartialEq`, `PartialOrd`, `Ord`, `Hash`, and `Drop` impls, used by formatting, cloning, comparison, sorting, and scope exit
- `Deref` auto-deref for method calls, fields, `*`, and indexing
- `From`, `Into`, `TryFrom`, `TryInto`, `FromStr` with `parse`, and `?` that converts errors, including into `Box<dyn Error>`
- Lifetime parameters on structs and impls, and references stored in structs, tuples, vectors, and maps
- Items nested inside function bodies, non-scalar `const` items, `static mut`, and `unsafe` blocks
- Drops in Rust order at scope exit, on reassignment, for discarded temporaries, and through `mem::drop`
- Files, directories, paths, environment variables, command-line arguments, and child processes, with OS errors reported as rustc reports them
- Raw pointers: `*const T` and `*mut T`, casts and coercions from references and between pointers, `&raw const`, `&raw mut`, `ptr::addr_of!`, dereferences that must be inside `unsafe`, element arithmetic with `add`, `sub`, `offset`, and `offset_from`, comparisons, null pointers, pointer-to-integer casts and integers cast back to the pointer they came from, `{:p}` formatting, and `NonNull`
- Byte-level aliasing through pointer casts between plain types (integers, floats, `bool`, `char`, and arrays, `#[repr(C)]` structs, and unions of them): reading and writing the bytes of an integer, float, array, or struct through `*const u8`, `slice::from_raw_parts(ptr as *const u8, n * 4)`, `ptr::copy_nonoverlapping` between differently typed buffers, `read_unaligned` and `write_unaligned`, `write_bytes`, `align_offset`, and `mem::offset_of!`, all agreeing with `to_ne_bytes`
- Casts from `*mut MaybeUninit<T>` to `*mut T` that write through to the wrapped values, and `Box<[MaybeUninit<T>]>` buffers from `into_boxed_slice`
- Raw pointer types are neither `Send` nor `Sync`, and `unsafe impl Send` and `unsafe impl Sync` opt a type back in
- Unions with one-field construction, field reads that must be inside `unsafe`, reinterpretation between integer, float, bool, char, array, and `#[repr(C)]` struct fields as little-endian bytes, and union patterns such as `U { a: 1 }` and `U { b }` in `match`, `let`, and `if let` inside `unsafe`
- `mem::transmute` between same-sized plain types and `#[repr(C)]` structs, and from arrays of `MaybeUninit<T>` to arrays of `T`, rejected at compile time when the sizes differ
- `extern "C"` and `unsafe extern "C"` blocks whose functions run from the C library through ctypes, with scalar, pointer, and C string arguments, plus `extern "C" fn` definitions and pointer types
- Variadic foreign functions such as `printf` and `snprintf`, with C string, integer, `f64`, and pointer arguments, and `f32` or narrow integer arguments rejected as rustc rejects them. C's buffered standard output interleaves with the program's line-buffered output in the order a rustc binary produces
- `extern "C" fn` callbacks passed to C, such as `qsort` and `bsearch` comparators, reading the C buffers they are given
- Foreign statics such as `extern "C" { static environ: *const *const c_char; }`, whose reads must be inside `unsafe`
- `c"..."` C string literals
- `async fn`, including methods, `async` and `async move` blocks, async closures, and `.await` on futures and `IntoFuture` values, with `await` outside an async body rejected
- Futures are `Send` only when everything they hold is: an `async` block or `async fn` future that keeps an `Rc`, a `RefCell` or `Mutex` guard, or a raw pointer in a `let` binding in scope at an `.await` is rejected where `Send` is required, as with `thread::spawn(move || block_on(fut))` or an `F: Future + Send` bound, with rustc's `future cannot be sent between threads safely`, while one scoped in a block that ends before the `.await` is not held. As in rustc, a binding moved away with `drop` before the `.await` still counts
- Lazy futures: an async body runs only when polled, suspends at an `.await` whose future is pending, and drops its live locals when an unfinished future is dropped
- `async fn` in traits, with default bodies and per-impl overrides, called through generic bounds
- Hand-written `Future` impls with `self: Pin<&mut Self>` receivers, `self: Arc<Self>` and `self: &Arc<Self>` receivers, and block_on loops and task-queue executors over `Pin<Box<dyn Future>>`

## What the standard library has

`std.rs` is the standard library. It is ordinary Rust that the interpreter parses and checks with every program. Functions without bodies are intrinsics implemented in Python.

- `Iterator` and `IntoIterator` as real traits, so user iterators get every adapter: `map`, `filter`, `filter_map`, `flat_map`, `flatten`, `enumerate`, `zip`, `chain`, `skip`, `take`, `step_by`, `peekable`, `scan`, `take_while`, `skip_while`, `inspect`, `rev`, `cycle`, `by_ref`, and the rest
- Terminal iterator methods such as `fold`, `sum`, `product`, `count`, `min`, `max`, `min_by_key`, `position`, `find`, `any`, `all`, `partition`, `unzip`, `try_fold`, `partial_cmp`, `is_sorted_by`, `is_sorted_by_key`, and `collect` into vectors, strings, maps, sets, deques, heaps, `Option`, and `Result`
- `Option` and `Result` combinators like `map`, `and_then`, `ok_or`, `unwrap_or_else`, `take`, `as_ref`, `as_slice`, `as_deref` on `Result`, `unwrap_unchecked`, and `transpose`
- Slice and `Vec` methods including sorting, binary search, `windows`, `chunks`, `dedup`, `retain`, `drain`, `split_at_mut`, `split_at_checked`, `rsplit`, `splitn`, `rsplitn`, `split_inclusive`, `first_chunk`, `last_chunk`, `split_first_chunk`, `as_chunks`, `as_rchunks`, `fill_with`, `swap_with_slice`, `copy_within`, `strip_prefix`, `get` with a range, `extract_if` (lazy: it removes as it is advanced, and dropping it early keeps the rest), `pop_if`, `extend_from_within`, `leak`, `slice::from_ref`, `join` with an element or a slice separator, `concat`, and `TryFrom<Vec<T>>` and `TryFrom<Box<[T]>>` for `Box<[T; N]>`
- `str`, `String`, and `char` methods with Rust's UTF-8 byte offsets and patterns that can be a char, a string, a char set, or a closure
- Integer and float methods with Rust's overflow, wrapping, saturating, and rounding rules, including `to_be`, `cast_signed`, `unbounded_shl`, the `strict_*` methods, `checked_next_multiple_of`, `classify` with `FpCategory`, `next_up`, `next_down`, and signed zeros from `floor`, `ceil`, `trunc`, and `round_ties_even`
- `std::num` with `NonZero<T>`, its `MIN`, `MAX`, and `BITS` constants, and its `NonZeroU8` to `NonZeroIsize` aliases, `Wrapping`, `Saturating`, and the parse and conversion errors with `IntErrorKind`
- `HashMap`, `HashSet`, `BTreeMap`, `BTreeSet`, `VecDeque`, `LinkedList`, and `BinaryHeap`, with the entry API and the `hash_map` and `btree_map` `Iter`, `IterMut`, and `IntoIter` types, lazy `extract_if` on all four maps and sets (with a range on the B-tree ones), and `BTreeMap::range_mut`
- `BinaryHeap` keeps rustc's exact element layout (bottom-up heapify for `from` and `collect`, a sift to the bottom for `pop`, and rustc's tail rebuild for `extend`, `append`, and `retain`), so `iter`, `{:?}`, and `into_vec` print what a compiled program prints, and `peek_mut` returns a `PeekMut` that sifts the top down when dropped after a write and supports `PeekMut::pop`
- `Vec` and `VecDeque` capacity that follows rustc's `RawVec`: `with_capacity`, `reserve_exact`, `try_reserve` with `TryReserveError`, `shrink_to_fit`, and `shrink_to` set it exactly, pushes, `reserve`, and extends grow it by doubling with rustc's minimum non-zero capacity for the element size, `vec!`, `collect`, and `clone` are exact, zero-sized elements report `usize::MAX`, and `spare_capacity_mut` hands out `MaybeUninit` slots that `set_len` adopts
- `sort_unstable`, `sort_unstable_by`, `sort_unstable_by_key`, and `select_nth_unstable` with its `_by` and `_by_key` forms are ports of rustc's ipnsort and introselect, including the small-sort it picks by element size and `Copy`, so equal elements end up where a compiled program puts them
- `Rc` and `Arc` from `&str`, `String`, `Vec<T>`, slices, arrays, `Box<T>`, `Box<str>`, and `Box<[T]>`, and collected into `Rc<[T]>`, plus `Rc::new_cyclic` and `Arc::new_cyclic`
- `Rc`, `Weak`, `RefCell`, `Cell`, `Mutex`, `RwLock`, `Condvar`, `Barrier`, `Once`, `OnceCell`, `LazyCell`, `OnceLock`, `LazyLock`, `Ref::map`, `Ref::filter_map`, `RefMut::map`, and atomics
- `thread::spawn`, `thread::scope`, and `mpsc` channels
- `std::time` with `Duration` (checked, saturating, and float arithmetic, scalar-first `3 * duration`, `try_from_secs_f64`, and rustc's `Debug` text such as `1.5s`, `250ms`, and `1.000000001s` with precision, width, and sign), `Instant`, `SystemTime`, `UNIX_EPOCH`, and `SystemTimeError`, panicking with rustc's messages on overflow
- `std::io` with the `Read`, `Write`, `BufRead`, and `Seek` traits and their default methods, `BufReader`, `BufWriter`, `LineWriter`, `Cursor`, `copy`, `read_to_string`, `sink`, `empty`, stdin, stdout, and stderr, and `io::Error` with every stable `ErrorKind`, raw OS error codes, and rustc's `Display` and `Debug` text such as `No such file or directory (os error 2)`
- `std::fs` with `File`, `OpenOptions`, `read_to_string`, `read`, `write`, `copy`, `rename`, `remove_file`, `create_dir_all`, `remove_dir_all`, `metadata` with `modified`, `accessed`, and `created` timestamps, `read_dir` with `DirEntry`, and permissions, with rustc's `Debug` output for `Metadata`, `Permissions`, `FileType`, and `DirEntry`. `File` descriptors are numbered as a fresh process would number them, starting at 3
- `std::path` with `Path`, `PathBuf`, `Components`, `ancestors`, `strip_prefix`, and the file name, stem, and extension methods, plus `std::ffi::OsStr` and `OsString`; `AsRef<Path>` accepts `&str`, `String`, `Path`, `PathBuf`, and references to them
- `std::process` with `Command` (arguments, environment, working directory, and piped, null, or inherited stdio), `Child` with `wait`, `try_wait`, `kill`, and `wait_with_output`, `Output`, `ExitStatus`, `exit`, and `ExitCode`
- `std::env` with `args` (the source path without `.rs`, then any arguments given after it on the command line), `var`, `var_os`, `vars`, `set_var`, `remove_var`, `current_dir`, `set_current_dir`, `temp_dir`, and `env::consts`
- `std::ptr` with `read`, `write`, `swap`, `replace`, `copy`, `copy_nonoverlapping`, `write_bytes`, the unaligned and volatile variants, `null`, `null_mut`, and `NonNull`, pointer methods such as `align_offset`, `is_aligned`, `copy_to`, and `copy_from`, plus `as_ptr`, `as_mut_ptr`, `slice::from_raw_parts`, and `Box::into_raw`, `from_raw`, and `leak`
- `std::mem` layout queries that follow rustc's rules for primitives, arrays, tuples, reordered and `#[repr(C)]` structs, `#[repr(u8)]`-style enums, unions, and pointer niches, plus `MaybeUninit` and `ManuallyDrop`
- `std::ffi` with the `c_int`-style aliases, `CString`, `CStr`, `NulError`, `OsString`, and `OsStr`, and `std::os::raw`
- `std::net` with `TcpListener`, `TcpStream`, `UdpSocket`, `SocketAddr`, `IpAddr`, `Ipv4Addr`, and `Ipv6Addr` parsing and display, and `ToSocketAddrs` for strings and `(host, port)` pairs, declaring `type Iter: Iterator<Item = SocketAddr>` as std does. Blocking socket calls let other threads run, so a server thread and a client on the main thread can talk
- `std::os::unix` extension traits: `fs::PermissionsExt`, `fs::MetadataExt`, `fs::FileTypeExt`, `fs::DirEntryExt`, `fs::symlink`, `process::ExitStatusExt`, `process::CommandExt` with `arg0`, `exec`, and `pre_exec` (the closures run in the forked child before `exec`, and an `Err` fails the spawn with its OS error, `EINVAL` for an error without one), `ffi::OsStrExt` and `OsStringExt`, and `io::AsRawFd`, `FromRawFd`, and `IntoRawFd` (also under `std::os::fd`)
- `std::future` (`Future`, `IntoFuture`, `ready`, `pending`, `poll_fn`), `std::pin` (`Pin`, `pin!`, `Box::pin`), `std::marker::PhantomPinned`, and `std::task` (`Context`, `Poll`, `Waker` with `Waker::noop` and `Waker::from_raw`, `RawWaker`, `RawWakerVTable`, and `Wake` for `Arc` wakers)
- `std::panic` with `catch_unwind`, `resume_unwind`, `panic_any`, `set_hook`, `take_hook`, `PanicHookInfo`, `Location`, and `AssertUnwindSafe`

## Match something

```rust
struct Point { x: i32, y: i32 }
enum Delivery { Arrived(Point), InTransit }

fn main() {
    let parcel = Delivery::Arrived(Point { x: 3, y: 4 });
    match parcel {
        Delivery::Arrived(Point { x, y }) => println!("Left at ({x}, {y})"),
        Delivery::InTransit => println!("Probably on a truck"),
    }
}
```

## Check it

```sh
python3 -m unittest -v
```

The interpreter runs with Python alone. With `rustc` installed, the tests also check the same programs against Rust.

The `programs` folder holds Rust programs whose expected output and exit status came from rustc. The tests run each one through the interpreter and compare. To record rustc's output for a new program, add it to the folder and run:

```sh
python3 programs/bless.py programs/new_program.rs
```

## Move something

```rust
struct Parcel(i32);
struct Shipment { first: Parcel, second: Parcel }

fn main() {
    let mut shipment = Shipment { first: Parcel(1), second: Parcel(2) };
    let taken = shipment.first;
    println!("Moved {}. Still have {}.", taken.0, shipment.second.0);
    shipment.first = Parcel(3);
    let rebuilt = shipment;
    println!("Rebuilt with {}.", rebuilt.first.0);
}
```

## Borrow something

```rust
fn add(value: &mut i32, delta: i32) {
    *value += delta;
}

fn main() {
    let mut balance = 3;
    let borrowed = &mut balance;
    add(borrowed, *borrowed);
    println!("{balance}");
}
```

The implicit mutable reborrow activates when `add` is called, so the second argument can read the old balance. The program prints `6`. No interest was charged.

## Return something borrowed

```rust
struct Pair { left: i32, right: i32 }

fn left(pair: &mut Pair) -> &mut i32 {
    &mut pair.left
}

fn main() {
    let mut pair = Pair { left: 3, right: 5 };
    let borrowed = left(&mut pair);
    *borrowed += 1;
    println!("{}", pair.left);
}
```

The returned reference keeps the argument borrowed until its last use. The program prints `4`.

## Generalize something

```rust
use std::fmt::Debug;

#[derive(Default)]
enum Maybe<T> {
    Present(T),
    #[default]
    Absent,
}

fn inspect<T: Debug>(item: Maybe<T>) {
    match item {
        Maybe::Present(value) => println!("Found {value:?}"),
        Maybe::Absent => println!("Still looking"),
    }
}

fn main() {
    inspect(Maybe::Present(7));
    inspect(Maybe::<bool>::default());
}
```

The first call infers the type argument from `7`. The second specifies `bool` explicitly. The program prints `Found 7` and `Still looking`.

## Count something

```rust
trait Count {
    const LENGTH: usize;
    fn count(&self) -> usize { Self::LENGTH }
}

struct Batch<T, const N: usize>([T; N]);

impl<T, const N: usize> Count for Batch<T, N> {
    const LENGTH: usize = N;
}

macro_rules! batch {
    ($($item:expr),+ $(,)?) => { Batch([$($item),+]) };
}

fn main() {
    let batch = batch!(10, 20, 30,);
    println!("{}", batch.count());
}
```

The array length infers the const argument `N`. The trait's default method reads the implementation's associated constant and prints `3`.

## Pass a trait object

```rust
trait Measure {
    fn read(&self) -> i32;
}

struct Meter(i32);
impl Measure for Meter {
    fn read(&self) -> i32 { self.0 }
}

fn report(value: &dyn Measure) {
    println!("{}", value.read());
}

fn main() {
    let meter = Meter(7);
    report(&meter);
}
```

## Run a Cargo project

```sh
python3 rust_in_python.py run [--bin NAME] [-p PACKAGE] [--features F] [--no-default-features] [-- ARGS]
python3 rust_in_python.py test [FILTER] [--lib | --bin NAME | --test NAME] [-- --exact --ignored --include-ignored]
python3 rust_in_python.py check
python3 rust_in_python.py --manifest-path path/to/Cargo.toml [--bin NAME] [-- ARGS]
```

The commands look for `Cargo.toml` in the current folder and its parents, or take `--manifest-path`; a bare `--manifest-path` means `run`. Manifests are read with `tomllib`, or on Python 3.10 with a small parser for the subset manifests use. Each package's library, binaries (`src/main.rs`, `src/bin/*.rs`, `src/bin/*/main.rs`, and `[[bin]]` entries, picked with `--bin` or `default-run`), and integration tests in `tests/` are crates with the package's edition, defaulting to 2015 as Cargo does. Binaries and tests import the package library by its `[lib]` name. `path` dependencies, in `[dependencies]` and, for tests, `[dev-dependencies]`, become extern crates with their own editions and their own enabled features; renamed dependencies, optional dependencies, `dep:` and `crate/feature` feature entries, `--features`, `--all-features`, and `--no-default-features` follow Cargo's rules. Workspaces load their `members` (globs included), inherit `[workspace.package]` and `[workspace.dependencies]` entries marked `workspace = true`, and pick a package with `-p`; `test` and `check` in a virtual workspace cover every member. A crates.io or git dependency is an error that names it, since nothing is downloaded.

A dependency with `[lib] proc-macro = true` is compiled by `rustc` into `target/rust-in-python` (rebuilt when its sources change) and its derive, function-like, and attribute macros expand through the rustc macro host. Its users' other path dependencies get rustc metadata builds next to it so rustc can resolve their imports while it expands.

`test` runs every `#[test]` function one at a time with `cfg(test)` set for the crate under test only, captures each test's output and panic message, and prints what `cargo test -- --test-threads=1` prints on standard output: `running N tests`, one line per test, the `failures:` sections with captured output, `should_panic` notes, and `test result:` totals, with the time shown as `0.00s` and no thread ids in panic messages. Targets run in Cargo's order (library, binaries, integration tests, then a documentation-test section), and the first failing target stops the run with exit status 101. The `projects` folder holds example projects; `python3 projects/bless.py` records Cargo's output for them in `projects/expected.json`, and the tests compare against Cargo itself when it is installed.

## Load a source dependency

```sh
python3 rust_in_python.py --extern-source utility=../utility/src/lib.rs program.rs
```

Source dependencies have separate crate roots, module trees, and visibility rules. Import supported types and values with paths such as `utility::Report` and `utility::make`. On the command line, source dependency loading and compiled macro expansion run in separate modes; a Cargo project combines them.

## Load compiled macros

The optional host uses the installed Rust compiler to expand declarative macros from compiled `.rlib` crates and procedural macros from dynamic libraries. Pass the name and path of each crate.

```sh
python3 rust_in_python.py --macro-extern rules=./librules.rlib --macro-extern demo_macros=./libdemo_macros.so program.rs
```

On macOS, use the compiled `.dylib` path. `--proc-extern` is an alias for `--macro-extern`. Rustc supplies source spans to macro code in unmodified file-backed inputs. The host reads syntax contexts from rustc's expanded output to distinguish generated locals from caller locals. The Python checker still uses expanded-source coordinates for its own diagnostics, and user input that requires a rewrite can have different source positions.

## Compare a crate against rustc

```sh
python3 rust_in_python.py --check src/main.rs
python3 conformance.py --json src/main.rs examples/another_root.rs
```

Pass each crate's root source file. The interpreter loads sibling modules from their `.rs` files or `mod.rs` directories. The conformance runner records the reference compiler version and checks acceptance before comparing standard output and exit status. It exits unsuccessfully on a mismatch, crash, or timeout. Exact diagnostic text is outside the comparison.

Both commands accept `--edition`, which defaults to 2021. Edition 2024 enables let chains and adds top-level const blocks and underscores to `expr` macro fragments.

## Scope

This is a tree-walking interpreter, so it is slow. A program that does a few million operations takes a while. Startup expands, parses, and checks the whole standard library together with the program each run, which costs about two and a half seconds on a 4-core cloud VM; a command-line run exits without freeing its heap. The standard library's lexed token trees are pickled to `$XDG_CACHE_HOME/rust-in-python` (or `~/.cache/rust-in-python`), keyed on a hash of the interpreter, `std.rs`, the edition, and the Python version, so only the first run lexes it; an unreadable or unwritable cache falls back to lexing. The checked program state is not cached because the standard library and the program are expanded and checked as one crate, and checker results are keyed by expression identity.

A raw pointer is a place in the interpreter plus an element offset, so pointer arithmetic works within one array, slice, or `Vec`. Casting a pointer to another pointee type views the pointee's bytes only for plain types: integers, floats, `bool`, `char`, and arrays, `#[repr(C)]` structs, and unions of them; other casts keep the place and only move between an array and its element type, or through `MaybeUninit` and `ManuallyDrop`. Reading through a byte view re-encodes the whole underlying value, so byte loops over large buffers are slow. The addresses that `{:p}` and pointer-to-integer casts show are made up, though they stay consistent within a run and an integer cast back to a pointer finds its place again. Unions and `transmute` reinterpret bytes only for those plain types. Foreign functions run from the C library already loaded into the Python process; a pointer into interpreter memory passes as a copy of the value or array it points into, written back after the call when the pointer is `*mut`. Defining a C-variadic function (`...` in an `unsafe extern "C" fn` body) and `VaList` are not supported. A foreign static is read once, at its first use.

The move checker tracks record and tuple-struct fields separately and treats enum payloads as a single storage location. Function signatures can tie reference returns, including string slices, to input lifetimes, and at calls the borrow checker uses those declared input regions, including bounds between lifetimes.

The borrow checker is strict where it can trace a reference and permissive where it cannot. References stored in tuples, arrays, vectors, maps (including through `entry(..).or_default()` chains), the program's own structs and enums, and standard library values such as iterators, lock guards, and map entries are held by the local that stores them. A reference a closure returns borrows what the closure captured, an `FnMut` closure cannot hand out a `&mut` into its captures, and a trait object bounded by a lifetime, like `Box<dyn Fn() -> &'a T + 'a>`, holds the borrows of that lifetime. A value moved away on only some paths is still dropped at scope end on the others, as rustc's drop flags do, and references destructured by nested patterns from tuple literals, like `let ((a, b), c) = ...`, each keep only their own borrow. A closure whose result is a `'static` reference, including one read out of a `static` or `const` item, keeps no borrow of its captures, and an item taken from a mutable borrowing iterator stays usable after the iterator is moved or dropped. An `async` body's future holds the `let` bindings in scope at each `.await`, as rustc's scope-based analysis does, but not temporaries that live across an `.await` inside one statement, like a lock guard in a `match` scrutinee, or bindings from `match` and `if let` patterns. Trait objects ignore their `+ Send` and `+ Sync` markers, so coercing a `!Send` value into `Box<dyn Future + Send>` is accepted. `RefCell` checks its borrows at runtime and panics on a conflict, as in Rust. Programs that rustc accepts run. Some programs that rustc rejects for those reasons also run.

Generic bodies are checked against their declared trait bounds. Const parameters support integer widths, `bool`, and `char`. Dependent const expressions cover checked arithmetic and comparisons with structural matching, plus Rust's unit-array bound syntax. Constant evaluation reports overflow, division by zero, out-of-bounds indexing, and panics as compile errors and stops runaway loops after 500,000 steps. It reads the crate's own types and inherent impls, so trait methods (`Ord::min` is not const in rustc either), generic type parameters other than const parameters, and standard library methods beyond the integer, `char`, `str`, slice, and `Option` ones it knows leave a non-scalar constant to be computed at first use instead.

Trait objects support shared and mutable references, `Box`, and `Rc`. Generic associated types support type, const, and lifetime parameters. Higher-ranked equalities can tie a projected reference to its receiver's borrow. Trait specialization and inference for unconstrained lending projections remain open.

Declarative macros preserve definition-site local bindings and labels, caller-supplied tokens, and fragment opacity. Textual inheritance, `#[macro_use]` modules, `#[macro_export(local_inner_macros)]`, crate-root paths, and macro re-exports work within a crate. Python diagnostics for source files point to the original file and use the invocation location for generated macro tokens. The optional host supports compiled cross-crate macro expansion and generated local bindings.

Threads are green threads that run one at a time. A spawned thread starts at once, and the scheduler switches threads when one blocks on a lock, channel, condition variable, barrier, or join, when one yields or sleeps, and after a time slice of loop iterations, so a thread spinning on an atomic another thread sets still finishes. Every run takes the same schedule, so programs whose output rustc fixes print the same output, while output that depends on timing shows one valid interleaving. `HashMap` and `HashSet` iterate in insertion order, which rustc never promises, so output that prints them unsorted can differ from a compiled run. An async body runs on its own Python thread that hands control back and forth with whoever polls it, so only one runs at a time. `Unpin`, `Send`, and `Sync` follow rustc's auto-trait rules, and an opaque `impl Trait` return leaks them from the type it hides, so `-> impl Future` over `std::future::ready` is `Unpin` while one over an `async` block is not. Native code generation is not implemented.

Cargo support covers self-contained projects. Build scripts (`build.rs`), target-specific dependencies, profiles, and `cargo bench` are not supported, `--release` is accepted and ignored, and procedural macro crates must not have dependencies of their own. Documentation tests are not run: the `Doc-tests` section always reports 0 tests, with a note on standard error when the library's doc comments contain code blocks. Tests run one at a time, libtest's `--nocapture`, `--show-output`, and quiet formats are not provided, and a procedural macro crate's own `#[test]` functions cannot run, since its code needs the compiler's `proc_macro` crate. A crate that itself uses procedural macros is expanded by rustc as a whole, which removes its `#[test]` functions, so its unit tests are not collected; put them in a crate or integration test that does not import the macros directly.

File, process, and environment operations call the host operating system through Python, so their results are real. Paths, OS strings, and environment values are UTF-8, so non-UTF-8 file names are out of reach. `OsStr::from_bytes` and `OsString::from_vec` replace invalid UTF-8 with U+FFFD. `String` capacity is not tracked, so `String::capacity` reports the length. A `Vec` extended from an iterator without an exact size grows to the needed length in one step instead of doubling repeatedly, and a separately built vector assigned over a `Vec` keeps the old allocation size when it fits. `slice::Iter::as_slice` and `IterMut::into_slice` are missing because a slice iterator does not keep its position as a slice. When the interpreter's standard output is captured in memory rather than being the real terminal, a child's inherited standard output is collected and written when the parent waits for it.
