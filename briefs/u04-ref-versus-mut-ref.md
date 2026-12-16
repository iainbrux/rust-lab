# U04 `&T` versus `&mut T`

<!-- pointers: roundtrip, Transport, send, recv, ReplayTransport, finished, pending_events, queued_events -->

Phase 1. Rust has two kinds of reference: `&T`, shared
and read only, and `&mut T`, exclusive and writable. At any moment a value can
have many shared references or one exclusive reference, never both. That rule
is most of what people mean by "the borrow checker".

## 1. Prerequisites

U02, because a reference is the way to use a value without taking ownership of
it, and that only means something once moves do. U03 is not needed for the
concept, but its exercise is where you first wrote `&self`.

## 2. What trips people up

`&x` takes the address and `*r` follows it, as in U02. What is new is that
there are two kinds of address.

- **Having the address does not mean you can write.** `&T` lets you look.
  `&mut T` lets you change, and while it exists nobody else can even look. You
  pick one every time, and the signature shows which.
- **It is checked when you compile.** "Many readers or one writer" is normally
  a rule you enforce by hand with a lock, and get wrong at runtime. Rust
  enforces it at compile time, for every reference, with no lock and no cost
  when the program runs.
- **It matters even with one thread.** Pushing onto a `Vec` may have to move
  its contents to a bigger allocation and free the old one. A reference to an
  element taken before the push would then point at freed memory. That is why
  a live reference into a `Vec` and a push to the same `Vec` cannot overlap.
  Experiment A in section 5 shows the compiler stopping it.
- **`mut` appears in two places and they are different.** `let mut x` says the
  variable may be changed. `&mut x` makes an exclusive reference to it. You
  need the first to be allowed the second.

## 3. Concept

The Rust Programming Language, the "Understanding Ownership" chapter, section
"References and Borrowing". "The Slice Type", the section after it, is worth
reading too, since the exercise uses slices. Then the "Common Collections"
chapter, section "Storing Lists of Values with Vectors", and stop there: the
exercise is built on a `Vec`, and that section also shows a loop that changes
each element.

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

### New tools the exercise needs

None of these has come up in an earlier unit. Each is small, and each is
something the exercise cannot be done without.

**Arrays.** `[u8; 64]` reads as `[element type; how many]`: exactly 64
bytes, side by side, stored wherever the array is declared, with no heap. The
length is part of the type, so `[u8; 63]` is a different type and cannot be
passed where `[u8; 64]` is wanted. An array cannot grow. `[0u8; 64]` makes 64
zeros, `[1, 2, 3]` lists the elements, and `a[0]` is the first. An array of
`Copy` elements is itself `Copy`. The worked example uses `[u8; 64]` because
every report the keyboard sends or receives is exactly 64 bytes, so the type
makes a wrong length impossible.

**`Vec`.** A growable list that owns its elements on the heap. `Vec::new()`
makes an empty one, `vec![1, 2, 3]` makes one with values in it, `.push(x)`
adds to the back, `.len()` counts, and `v[0]` is the first element. The
Book section above covers all of it.

**Slices from a `Vec` or an array.** A slice, `&[T]`, is an address plus a
length: a view onto elements that live somewhere else. You do not have to
build one by hand. A `&Vec<u16>` or a `&[u16; 3]` is accepted wherever a
`&[u16]` is wanted, and the same goes for the `&mut` kinds.

    let v = vec![1u16, 2, 3];
    let whole: &[u16] = &v;        // all of it
    let part: &[u16] = &v[1..];    // [2, 3]
    let lit: &[u16] = &[4, 5];     // straight from an array literal, handy in tests

**Looping over a slice.** What the loop variable is depends on what you loop
over. Over `&v` (or a `&[T]`), each element arrives as a `&T`: you can read it,
and `*x` gives you the value. Over `&mut v` (or a `&mut [T]`), each arrives as
a `&mut T`, and assigning through it with `*x = ...` changes the element in
place. `.iter()` and `.iter_mut()` are the same two loops spelled as method
calls.

    let mut w = vec![1, 2, 3];
    for x in &mut w { *x *= 10; }  // w is now [10, 20, 30]

**Widening a number.** Rust never converts between integer types for you, not
even from a smaller type to a larger one. Ask for it:

    let small: u16 = 300;
    let wide = u32::from(small);   // or: small as u32

Both work here. The difference: `u32::from` only exists where the conversion
can never lose anything, while `as` also converts downwards and silently
drops the bits that do not fit. Prefer `from` when it is available.

**Taking a value out of something you only borrow.** *New, and needed in
step 5. Try step 5 first, and come back here once you have read the error.*
You cannot move a value out through a reference: that is E0507, as in U02 and
U03. With a `&mut`, though, you can swap something else in at the same moment,
so the borrowed place is never left empty. `std::mem::take` does exactly
that, putting the type's empty value in and handing you what was there:

    let mut names = vec![String::from("a"), String::from("b")];
    let r = &mut names;
    let old = std::mem::take(r);   // `old` owns both strings; `names` is now empty

`std::mem::replace(r, something)` is the same idea when you want to choose
what goes in.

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

`crates/wh-device/src/replay.rs` shows that concretely. Everything needed from
it is quoted here, so there is no need to open it: its tests call functions
from `frame.rs`, which U10 asks you to write blind. `ReplayTransport` has a
field `pos: usize`, its place in a recorded script. Inside its `send`:

    self.pos += 1;

That line is only legal because `send` has `&mut self`. Its `recv` begins:

    fn recv(&mut self, _timeout: Duration) -> Result<[u8; 64], DeviceError> {
        match self.script.get_mut(self.pos) {
            Some(Entry::In(bytes)) => {
                let b = *bytes;
                self.pos += 1;
                Ok(b)
            }

`self.script.get_mut(self.pos)` looks up the entry at the current position
(`None` if there is none). When it is an incoming report, `recv` copies it out
and moves `pos` on by one, so the next call returns the next report.

A few lines above, in the same file:

    pub fn finished(&self) -> bool {
        self.pos == self.script.len()
    }

`finished` only compares, so it asks for `&self` and no more.

### A matched pair

Near the end of the `impl` block in `session.rs`, two methods over the same
queue. They are quoted here with their doc comments, so you do not need to
open that file (see section 6 for why):

    /// What arrived uninvited while this session worked, drained: a caller reports each event
    /// once, and a second call answers nothing. Returns an owned `Vec`, not a lazy `Drain`: a
    /// short-circuiting read (`.any(...)`) over a `Drain` still silently discards whatever it
    /// never yielded, since dropping a `Drain` finishes draining the queue regardless.
    pub fn pending_events(&mut self) -> Vec<BoardEvent> {

    /// The same queue borrowed, not drained, for a caller asking only whether the board has
    /// spoken: taking nothing leaves the two above to report each event exactly once.
    pub fn queued_events(&self) -> impl Iterator<Item = &BoardEvent> {

Ignore the return types. The first empties the queue and hands back what was in
it, so it needs `&mut self`. The second only looks, so it takes `&self`. The
doc comment on the second opens with the whole idea: "The same queue borrowed,
not drained".

Leave the first doc comment until section 6 question 4 tells you to read it.
Two words in it are new. A `Drain` is a way of handing out a queue's items one
at a time, removing each as it goes, instead of all at once in a `Vec`. A
"short-circuiting read" such as `.any(...)` stops as soon as it has its answer,
so it may not take every item. ("The two above" in the second comment means
`pending_events` and another method just above it that also empties the
queue.)

What makes these good examples: in every case you can tell from the signature
alone, without reading a line of the body, whether calling the function can
change the thing you pass it.

## 5. Exercise

Requirements, each with examples of what it must do. The examples tell you
what to build, not how. Choosing `&` or `&mut` for each parameter is the
point of the unit, so the examples describe values before and after, never
the call syntax.

Start with `cargo new --lib units/u04-borrows`, inheriting the edition from
the workspace.

1. **The struct.** Define `Inbox`, holding a queue of `u16` values in a
   private field (no `pub` on the field). A `Vec<u16>` is fine.

2. **`new`.** A constructor that takes no arguments and returns an empty
   inbox.

3. **`queued`.** It returns how many values are waiting, as a `usize`. It
   must work when the caller holds only a shared reference to the inbox.

4. **`push`.** It adds one `u16` to the back of the queue.

5. **`take_all`.** It returns everything waiting, oldest first, as a
   `Vec<u16>`, and leaves the inbox empty. Expect the first attempt to fail
   with E0507. Read it, then see "Taking a value out of something you only
   borrow" in section 3. Copying the queue and then clearing it also passes
   the tests, but it does the work twice.

   Steps 2 to 5 together, run in this order on one inbox:

   | Step | Do | Result |
   |---|---|---|
   | 1 | make it with `new` | |
   | 2 | ask `queued` | `0` |
   | 3 | `push` 5, then `push` 9 | |
   | 4 | ask `queued` | `2` |
   | 5 | call `take_all` | `vec![5, 9]` (5 first, it went in first) |
   | 6 | ask `queued` | `0` |
   | 7 | call `take_all` again | an empty `Vec` |

6. **`total`.** A free function (outside the `impl`). It takes a slice of
   `u16` that it only reads, and returns the sum as a `u32`.

   | Slice holds | Returns |
   |---|---|
   | 1, 2, 3 | `6` |
   | `u16::MAX`, `u16::MAX` | `131070` |
   | nothing (empty) | `0` |

   The second row is the trap. 131070 does not fit in a `u16`, and U00 showed
   what a debug build does on overflow. Each element has to become a `u32`
   before it is added ("Widening a number" in section 3).

7. **`clamp_all`.** A free function. It takes a slice of `u16` and a maximum
   (a `u16`). Every element above the maximum is lowered to the maximum, in
   the caller's own slice. It returns nothing.

   | Slice before | Maximum | Slice after |
   |---|---|---|
   | 5, 120, 30, 200, 100 | 100 | 5, 100, 30, 100, 100 |
   | 1, 2, 3 | 10 | 1, 2, 3 (unchanged) |
   | empty | 10 | empty (and no panic) |

   An element equal to the maximum is left alone: see the last 100 in row
   one. Changing elements as you loop over them is in "Looping over a slice"
   in section 3.

8. **Tests.** At least one test per row below.

   | Test | Asserts |
   |---|---|
   | inbox round trip | the seven steps from the table under step 5, each result checked |
   | total ordinary | 1, 2, 3 gives `6` |
   | total no overflow | `u16::MAX` twice gives `131070` |
   | clamp | 5, 120, 30, 200, 100 with maximum 100 becomes 5, 100, 30, 100, 100 |
   | two readers | push three values, then make two shared references to the inbox, `r1` and `r2`, and assert `queued` is `3` through each |

   **Why "two readers" exists.** Its assertions are trivial: of course the
   count is 3. What it really tests is that it compiles. It pins down step
   3's requirement that `queued` works with only a shared reference. If
   someone later changed `queued` to need exclusive access, this test would
   stop compiling (E0596, "cannot borrow `*r1` as mutable, as it is behind a
   `&` reference"), and the change would be caught before it shipped. A test
   whose job is to compile is unusual but legitimate: it protects a promise
   made by a signature rather than a value.

9. **Four experiments.** For each one, write the lines, read the whole error,
   and record three things in `docs/critiques/u04.md`: the error code, the
   line each label in the error points at, and what it objects to in
   address-and-keys terms. Then delete the lines.

   **Experiment A**, shared then exclusive:
   1. Make a `Vec` with three numbers in a `let mut` variable.
   2. Take a shared reference to its first element, in a variable `first`.
   3. Push a fourth number onto the `Vec`.
   4. Print `first`.
   5. Record: the error has three labels (where the shared borrow starts,
      where the exclusive borrow happens, where the shared one is used
      later). Note the line for each.
   6. Now swap steps 3 and 4 so the print comes before the push. It
      compiles. Record why.

   **Experiment B**, two sets of keys:
   1. `let mut n = 0;`
   2. Take a `&mut` to `n` in `a`, then another in `b`.
   3. Add 1 through `a`, then add 1 through `b`.
   4. Record the code, and which label says "first mutable borrow".

   **Experiment C**, no keys at all:
   1. Bind a new inbox with `let` and no `mut`.
   2. Call `push` on it.
   3. Record the code and the `help:` line's suggestion.

   **Experiment D**, a read-only slice:
   1. Change `clamp_all`'s slice parameter from the exclusive kind to the
      shared kind. Leave the body alone.
   2. Record the code. It depends on how your loop reaches the elements, so
      record whichever you get, and the exact words after "cannot".
   3. Put the parameter back.

10. **Clean.** `cargo test`, `cargo clippy --all-targets` and `cargo fmt
    --check` all pass at the root.

Clippy will have an opinion about a `new` that takes no arguments (the lint
is `new_without_default`). It wants `Inbox` to implement `Default`, a standard
trait that means "this type has an obvious empty value". Read the lint. Its
suggested fix writes that implementation out by hand, in syntax from U17.
`#[derive(...)]`, which you know from U01, can write it for you instead: a
derived `Default` fills each field with that field's own default, and for a
`Vec` that is an empty one.

## 6. Compare and critique

Put your `Inbox` next to the three `Session` signatures quoted in section 4:
`roundtrip`, `pending_events` and `queued_events`. Use the quotes rather than
opening `session.rs`: the body of `roundtrip`, a few lines below its
signature, names what is inside `FrameError`, which U10 asks you to design
yourself. Answer in `docs/critiques/u04.md`:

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
   holding that reference? (The doc comment on `pending_events`, quoted in
   section 4, argues for the owned version on other grounds. Read it after
   you have answered.)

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

5. Given:

       let mut x = 5;
       let r = &mut x;
       *r = 10;
       println!("{x}");

   (a) What does it print?
   (b) Delete the `*` on line 3, so it reads `r = 10;`. Which error code, and
   what type did the compiler expect on the left?
   (c) Put the `*` back and add `println!("{r}");` as a fifth line. Which
   error code now, and why did adding a line *after* the `println!("{x}")`
   break it?
