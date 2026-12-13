# U04 `&T` versus `&mut T`

<!-- pointers: roundtrip, Transport, send, recv, ReplayTransport, finished, pending_events, queued_events -->

Phase 1. Go has one pointer type. Rust has two kinds of reference: `&T`, shared
and read only, and `&mut T`, exclusive and writable. At any moment a value can
have many shared references or one exclusive reference, never both. That rule
is most of what people mean by "the borrow checker".

## 1. Prerequisites

U02, because a reference is the way to use a value without taking ownership of
it, and that only means something once moves do. U03 is not needed for the
concept, but its exercise is where you first wrote `&self`.

## 2. Coming from Go

What transfers: `&x` takes the address and `*p` follows it. A method with a
pointer receiver, `func (s *Session) Roundtrip(...)`, is the same idea as a
Rust method taking `&self` or `&mut self`.

What misleads:

- **A Go pointer always lets you write.** If you hold a `*T` you can change the
  `T`, and so can everyone else holding one. Rust makes you pick. `&T` lets you
  look. `&mut T` lets you change, and while it exists nobody else can even
  look.
- **Go checks none of this.** Two goroutines writing through two copies of a
  pointer is a data race you find at runtime, with the race detector if you are
  lucky. The rule you would enforce by hand with a `sync.RWMutex` (many readers
  or one writer) is the rule Rust enforces at compile time, for every
  reference, with no lock.
- **It matters even with one thread.** This Go compiles and is wrong:

      first := &s[0]
      s = append(s, 4)
      *first = 99

  If `append` had to grow the slice, `first` now points into the old backing
  array and the write is silently lost. The Rust version of the same three
  lines does not compile. That is the rule earning its keep with no
  concurrency anywhere.
- **`mut` appears in two places and they are different.** `let mut x` says the
  variable may be changed. `&mut x` makes an exclusive reference to it. You
  need the first to be allowed the second.

## 3. Concept

The Rust Programming Language, the "Understanding Ownership" chapter, section
"References and Borrowing". "The Slice Type", the section after it, is worth
reading too, since the exercise uses slices and they work as they do in Go.

Making a reference is called **borrowing**. The owner still owns the value. The
borrower has to be finished before the owner moves or drops it.

Your own picture carries the whole unit. `&car` is the address: the car is on
Second Street. `&mut car` is the address plus the keys. Hand out the address to
as many people as you like and they can all go and look. Hand out the keys and
there is exactly one set, and while someone has them nobody else gets the
address either, because what they would find parked there might be halfway
through a respray. Any number of people with the address, or exactly one
person with the keys, never both.

What to watch for:

- A borrow lasts until its last use, not until the end of the block. Two lines
  that conflict in one order can be fine in the other.
- Writing through a `&mut` needs the `*` when you assign to the whole value:
  `*r = 5;`. Method calls and field access go through without it.
- Comparing a value with a reference to it is a type error (E0308, expected
  `Car`, found `&Car`). The address is not the car.

The three errors you will meet, in the compiler's own words:

    error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
    error[E0499]: cannot borrow `n` as mutable more than once at a time
    error[E0596]: cannot borrow `v` as mutable, as it is not declared as mutable

E0502 is "someone has the address and you asked for the keys". E0499 is "the
keys are already out". E0596 is "there are no keys to this one": the variable
was not declared `mut`. ("Immutable" in these messages means shared, read
only.)

## 4. Worked example

`~/projects/keyboard-cli`, read only. Signatures only in this unit. What these
functions return, and the bodies of the ones in `session.rs`, are Phase 2 and
Phase 3.

### Both kinds in one signature

`crates/wh-device/src/session.rs`:

    pub fn roundtrip(&mut self, req: &[u8; 64]) -> Result<Vec<u8>, DeviceError> {

Read the parameters and stop at the `->`.

- `&mut self`: a roundtrip sends a request and waits for the reply. That
  changes the session's state: it drives the transport and may add to the
  session's queue of events. So it needs the keys.
- `req: &[u8; 64]`: the request is 64 bytes that the function only reads. It
  gets the address.

Each is the right choice, and neither could be the other. With `&self` the
function could not send. With `req: &mut [u8; 64]` every caller would have to
give up exclusive access to its request for nothing, and the signature would
be telling a lie about what the function does.

### Why sending needs the keys

`crates/wh-device/src/transport.rs`, the trait just below `DeviceError` (a
trait is Rust's nearest thing to an interface; U17 covers it):

    pub trait Transport {
        fn send(&mut self, report: &[u8; 64]) -> Result<(), DeviceError>;
        fn recv(&mut self, timeout: Duration) -> Result<[u8; 64], DeviceError>;
    }

The same split again. Note that `recv` is `&mut self` too. Receiving sounds
like reading, but it changes the transport: the next call must return the next
report, not the same one.

`crates/wh-device/src/replay.rs` shows that concretely. `ReplayTransport` has a
field `pos: usize`, its place in a recorded script. Inside its `send` you will
find:

    self.pos += 1;

That line is only legal because `send` has `&mut self`. A few lines above, in
the same file:

    pub fn finished(&self) -> bool {
        self.pos == self.script.len()
    }

`finished` only compares, so it asks for `&self` and no more.

### A matched pair

Back in `session.rs`, near the end of the `impl` block, two methods over the
same queue:

    pub fn pending_events(&mut self) -> Vec<BoardEvent> {

    pub fn queued_events(&self) -> impl Iterator<Item = &BoardEvent> {

Ignore the return types. The first empties the queue and hands back what was in
it, so it needs `&mut self`. The second only looks, so it takes `&self`. The
doc comment on the second opens with the whole idea: "The same queue borrowed,
not drained".

What makes these good examples: in every case you can tell from the signature
alone, without reading a line of the body, whether calling the function can
change the thing you pass it. Go cannot tell you that.

## 5. Exercise

Requirements only. Work it out from them.

Start with `cargo new --lib units/u04-borrows`, inheriting the edition from
the workspace.

1. Define a struct `Inbox` holding a queue of `u16` values in a private field.
2. A constructor `new` that returns an empty inbox.
3. A method `queued` that returns how many values are waiting. It must not
   need exclusive access.
4. A method `push` that adds one value to the back.
5. A method `take_all` that returns everything waiting, in order, as a
   `Vec<u16>`, and leaves the inbox empty.
6. A free function `total` that takes a slice of `u16` it only reads and
   returns the sum as a `u32`. Two values of `u16::MAX` must give the right
   answer, not a panic. You saw in U00 what overflow does in a debug build.
7. A free function `clamp_all` that takes a slice of `u16` and a maximum, and
   lowers every element above the maximum down to it, in place. It returns
   nothing.
8. Tests, at least these:
   - push twice, `queued` is 2, `take_all` returns both in order, `queued` is
     then 0, and a second `take_all` returns nothing;
   - `total` on an ordinary slice and on the `u16::MAX` case;
   - `clamp_all` changes the elements above the maximum and leaves the rest;
   - one test that takes two shared references to the same inbox and calls
     `queued` through both.
9. Four experiments. For each, write the lines, read the whole error, and
   record the error code and what it is objecting to, in terms of addresses and
   keys, in `docs/critiques/u04.md`. Then remove them.
   - Keep a reference to the first element of a `Vec`, push to the `Vec`, then
     use the reference. Then move the use above the push and see what changes.
   - Take two `&mut` to the same variable and use both.
   - Call `push` on an inbox bound with `let` and no `mut`.
   - Change `clamp_all` to take `&[u16]` and leave the body alone.
10. `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` all
    clean at the root.

Clippy will have an opinion about a `new` that takes no arguments. Read the
lint. Its suggested fix uses syntax from U17, but something you already know
from U01 satisfies it too.

## 6. Compare and critique

Put your `Inbox` next to `Session` in
`keyboard-cli/crates/wh-device/src/session.rs`. Compare signatures only:
`roundtrip`, `pending_events` and `queued_events`. Answer in
`docs/critiques/u04.md`:

1. Line your three methods up against their three. Which of yours matches
   `pending_events`, and which matches `queued_events`? Did you choose `&self`
   and `&mut self` the same way they did?
2. `roundtrip` takes `req: &[u8; 64]`. An array of 64 bytes is `Copy`, so
   `req: [u8; 64]` would also compile. What is the difference for the caller,
   and for the machine? Which would you have written?
3. `Transport::recv` takes `&mut self`. Suppose it took `&self`. What could
   `ReplayTransport` no longer do? What does that tell a caller who holds only
   a `&Session`?
4. Your `take_all` returns an owned `Vec<u16>`. It could have returned a
   reference to the queue instead. What would the caller be unable to do while
   holding that reference? (The doc comment on `pending_events` argues for the
   owned version on other grounds. Read it after you have answered.)

## 7. Self-check

Answer without looking. Each question is about the snippet above it.

1. Given:

       let mut v = vec![1, 2, 3];
       let first = &v[0];
       let second = &v[1];
       v.push(4);
       println!("{first} {second}");

   (a) Which line does the compiler reject, and with which error code?
   (b) In address-and-keys terms: who holds the address, and who is asking
   for the keys?
   (c) Swap the last two lines. Why does it compile now?

2. Given:

       let mut n = 0;
       let a = &mut n;
       let b = &mut n;
       *a += 1;
       *b += 1;

   (a) Which error code?
   (b) Which half of "any number of addresses, or exactly one set of keys" is
   broken here, and which half did question 1 break?

3. Given:

       let mut x = 5;                    // line 1
       let r = &mut x;                   // line 2
       fn bump(y: &mut i32) { *y += 1 }  // line 3

   (a) For each of the three `mut`s, say in a few words what it allows.
   (b) Delete the `mut` on line 1. What happens to line 2, and with which
   error code?

4. Using your own `Inbox`, and the signature

       fn f(a: &Inbox, b: &mut Inbox)

   say true or false for each, from the signature alone:
   (a) `f` can call `a.push(1)`.
   (b) `f` can call `b.take_all()`.
   (c) `f` can call `a.queued()`.
   (d) While `f` runs, the caller can read `b` through some other reference.

5. This Go compiles:

       s := []int{1, 2, 3}
       first := &s[0]
       s = append(s, 4)
       *first = 99
       fmt.Println(s[0])

   (a) What does it print, and why? (Think about the slice's capacity.)
   (b) Which line of the Rust in question 1 is the compiler refusing, to stop
   this happening?
