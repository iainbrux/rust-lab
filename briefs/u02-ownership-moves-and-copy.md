# U02 Ownership, moves and Copy

<!-- pointers: Um, to_mm, to_le, le_bytes_roundtrip, DeviceInfo, into_inner, FlakyTransport, roundtrip_retries_past_a_read_timeout -->

Phase 1. Every value has exactly one owner. Assigning it or passing it to a
function hands it over, unless the type is `Copy`. This is the one large idea Go
does not have, and everything in Phases 1 and 3 is built on it.

## 1. Prerequisites

U00, for a working sandbox and the `cargo test`, `cargo clippy --all-targets`
and `cargo fmt --check` routine. U01, for reading `#[derive(...)]`, `impl`
blocks and `self`.

## 2. Coming from Go

What transfers: assignment copies the bytes of the value, and no deeper. In Go,
`b := a` on a struct that holds a string copies the string header (a pointer and
a length) and both structs then share the same bytes on the heap. Rust's
`let b = a;` copies exactly the same bytes.

What misleads is what happens next:

- **Go leaves both `a` and `b` usable, because the garbage collector frees the
  shared bytes when the last user is gone.** Rust has no collector. It frees a
  value when its owner goes out of scope, so there must be exactly one owner.
  After `let b = a;` the owner is `b`, and the compiler refuses any later use of
  `a`. That handover is called a **move**. Nothing happens at runtime beyond the
  copy Go would have done. The difference is entirely in what the compiler lets
  you write afterwards.
- **Passing a struct to a Go function gives the function a copy and you keep
  yours.** Passing a value to a Rust function moves it in. You do not have it
  any more unless the function hands it back.
- **Go has no way to say "this type is cheap, just copy it".** Rust does: the
  `Copy` trait. A `Copy` type behaves the way every Go value does. Integers,
  floats, `bool` and arrays of `Copy` things are `Copy` already. Your own types
  are not unless you ask with `#[derive(Clone, Copy)]`, and the compiler only
  agrees if every field is `Copy` too.
- **There is no `defer` to free things.** When the owner goes out of scope the
  value is dropped, which means its memory is released and any cleanup code its
  type defines is run. You do not write a statement for it.

## 3. Concept

The Rust Programming Language, the "Understanding Ownership" chapter, section
"What Is Ownership?". Read that one section. The next section, "References and
Borrowing", is U04.

What to watch for:

- A move is decided by the type, not by how you write the assignment. The same
  line `let b = a;` is a move for a `String` and a copy for a `u16`.
- `.clone()` is the explicit, visible, possibly expensive copy. `Copy` is the
  implicit one, and it is only allowed for types where copying the bytes is the
  whole job. A `String` owns heap memory, so copying its bytes would make two
  owners of one allocation. That is why it can be `Clone` and never `Copy`.
- A method that takes `self` with no `&` takes the value itself. For a `Copy`
  type the caller keeps a copy and never notices. For any other type the call
  consumes the value.

### Moving out through a reference

You already have the picture for references: `&car` is the address ("the car is
on Second Street") and `*addr` means "go to Second Street and look at what is
parked there". One correction to carry from here on. `*addr` does not detach
the car or make a second one. It names the car where it stands.

So what does `let mine = *addr;` do? It tries to make `mine` the owner. For a
`Copy` type that is fine: you get your own copy and the original stays put. For
anything else it would be a move, and you cannot move something you were only
given the address of. The owner still expects it to be there. The compiler
says so:

    error[E0507]: cannot move out of `*addr` which is behind a shared reference

followed by the reason: ``move occurs because `*addr` has type `Label`, which
does not implement the `Copy` trait``. You will produce this error yourself in
section 5.

## 4. Worked example

Three short reads in `~/projects/keyboard-cli`. Remember rule 2 in `CLAUDE.md`:
read only, and no `cargo` in that directory.

### A `Copy` type: `Um`

`crates/wh-proto/src/value.rs`, the file U01 already took you through:

    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Um(pub u16);

`Um` is a newtype: a struct with one field, here a `u16` holding a distance in
micrometres. Its only field is `Copy`, so the derive is allowed.

Now the method U01 flagged:

    pub fn to_mm(self) -> f64 {
        self.0 as f64 / 1000.0
    }

`self` with no `&` means the method takes the `Um` by value. Because `Um` is
`Copy`, that costs two bytes and the caller keeps its own. The test
`le_bytes_roundtrip` at the bottom of the file proves it: `v` is passed by
value to `to_le` and then to `to_mm`, and is also compared in between, all
without complaint.

What makes it a good example: taking `self` by value is the right call for a
type this small. A reference would be eight bytes pointing at two.

Note in passing that the field is `pub`, so anyone can write `Um(9999)` and
skip the range check in `from_mm`. U16 comes back to that.

### A type that cannot be `Copy`: `DeviceInfo`

`crates/wh-proto/src/cmds.rs`:

    #[derive(Debug, Clone, PartialEq)]
    pub struct DeviceInfo {
        pub serial: String,
        pub firmware: String,
    }

`Clone` but no `Copy`, and not by choice. Both fields are `String`, and a
`String` owns heap memory, so the compiler would reject `Copy` here. Assigning a
`DeviceInfo` moves it. Getting a second one takes a visible `.clone()`.

### A move used on purpose: `into_inner`

`crates/wh-device/src/session.rs`. Read only the three things named here. The
rest of the file belongs to later units, and the body of `roundtrip` in
particular is Phase 2 and Phase 3 material.

First, in `impl<T: Transport> Session<T>` (ignore the `<T: Transport>` part,
which is U18; read `T` as "some transport type"):

    pub fn new(t: T) -> Self {

and

    pub fn into_inner(self) -> T {
        self.t
    }

`new` takes the transport by value, so the session becomes its owner.
`into_inner` takes `self` by value, so calling it uses the session up and hands
the transport back out. This is where `self` with no `&` would be a bug if it
were an accident: the session is gone afterwards. Here it is the point. The
name says so: by convention a method called `into_something` consumes its
receiver.

Then one test in the same file, `roundtrip_retries_past_a_read_timeout`. It
builds a `FlakyTransport` called `t` (a plain struct with no derives, so not
`Copy`), and then:

    let mut s = Session::new(t);

moves `t` into the session. From that line on `t` cannot be read. A few lines
later:

    t = s.into_inner();

moves the transport back out into the same variable, and the test can read
`t.recv_calls` again. The value went in, did its work, and came back out, with
one owner at every moment and nothing copied.

## 5. Exercise

Requirements only. Work it out from them.

Start with `cargo new --lib units/u02-ownership`, and make it inherit the
edition from the workspace as you did in U00.

1. Define `Ticks`, a newtype over `u16` that is `Copy`. Give it a method
   `halved` that takes `self` by value and returns a new `Ticks` with half the
   count.
2. Define `Label`, a newtype over `String`. Make it `Clone` and comparable with
   `==`. Try to make it `Copy` as well, read the error, write its error code
   down, and take the `Copy` back out.
3. Give `Label` a method `shout` that takes `self` by value and returns a
   `Label` with the text in upper case. This is the "take it and hand it back"
   shape.
4. Give `Label` a method `into_text` that takes `self` by value and returns the
   `String` inside.
5. Write a free function `char_count` that takes a `Label` by value and returns
   how many characters it holds.
6. Tests, at least these:
   - a `Ticks` is still usable after `halved` has been called on it;
   - take a reference to a `Ticks`, follow it with `*` into a new variable,
     check the new value equals the original, and then use the original again
     (the `Copy` twin of the third experiment below);
   - a `Label` passed to `char_count` gives the right count;
   - cloning a `Label`, passing the original to `char_count`, and then using
     the clone, all works;
   - `shout` followed by `into_text` gives the upper-case string.
7. Three experiments. For each one, write the line, read the whole error, and
   record the error code and the one sentence of the message that explains it
   in `docs/critiques/u02.md`. Then remove the line, since a test file that
   does not compile cannot stay.
   - Use a `Label` after passing it to `char_count`.
   - Use a `Label` after calling `shout` on it, without using the return value.
   - Take a reference to a `Label` and try `let mine = *the_reference;`.
8. `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` all clean
   at the root.

For the experiments, read the `help:` and `note:` lines as well as the first
one. The compiler usually names the exact line where the move happened and
suggests the fix. Deciding whether its suggestion is the right fix is your job.

## 6. Compare and critique

Put your `Ticks` and `Label` next to `Um` in
`keyboard-cli/crates/wh-proto/src/value.rs` and `DeviceInfo` in
`crates/wh-proto/src/cmds.rs`, and answer in `docs/critiques/u02.md`:

1. `Um` derives seven traits. Which of them did your `Ticks` need for the tests
   you wrote, and which did you leave out? For each one you left out, what
   could a caller of `Um` do that a caller of `Ticks` cannot?
2. `to_mm` and `to_le` take `self`. They could have taken `&self`. For a
   two-byte `Copy` type, is there any difference the caller can see? Would your
   answer change for `DeviceInfo`?
3. Your `shout` consumes the label and returns a new one. What does that force
   on a caller who wanted to keep the original? Is that a cost or a feature?
4. `Session::into_inner` consumes the session. What bug would be possible if it
   took `&self` and still returned the transport? (You do not need to know how
   it could be written. Ask who would own the transport afterwards.)

## 7. Self-check

Answer without looking. Each question is about the snippet above it.

1. Two versions of the same three lines:

       let a = String::from("hi");      let a: u16 = 5;
       let b = a;                       let b = a;
       println!("{a}");                 println!("{a}");

   (a) Which version compiles, and which is rejected, with which error code?
   (b) What is it about the type that makes the difference?

2. Given:

       struct Label(String);
       let a = Label(String::from("hi"));

   `a` holds a pointer to the bytes `"hi"` on the heap. Imagine `Label` were
   allowed to be `Copy`, so `let b = a;` copied `a`'s bytes into `b` and left
   both usable.
   (a) What do `a` and `b` each point at now?
   (b) At the end of the scope both are dropped. What happens to the `"hi"`
   bytes?
   (c) `let b = a.clone();` is allowed. What does `.clone()` do differently
   that avoids the problem in (b)?

3. Two snippets:

       // A                              // B
       let n: u16 = 5;                    let s = Label(String::from("hi"));
       let addr = &n;                     let addr = &s;
       let mine = *addr;                  let mine = *addr;

   (a) Which one compiles, and which gives E0507?
   (b) Both go through a reference, so that is not the difference. What does
   `u16` have that `Label` does not?
   (c) If B were allowed, how many owners would the `"hi"` bytes have?

4. Given:

       fn f() {
           let x = String::from("hi");
           if true {
               let y = String::from("yo");
           }                 // point 1
           println!("{x}");
       }                     // point 2

   (a) At which point is `y`'s heap memory freed?
   (b) At which point is `x`'s?
   (c) Is that worked out while the program runs, or when it is compiled?
