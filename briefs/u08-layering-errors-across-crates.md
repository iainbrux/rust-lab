# U08 Layering errors across crates

<!-- pointers: DeviceError, Frame, #[from], Batch, KeysetKindMismatch, roundtrip_many, StoreError, Io, load_backup, main.rs {e:#} -->

Phase 2. Real programs are built in layers, and each layer has its own error
type. This unit is about the joins between them: how `#[from]` lets `?` turn a
lower layer's error into a higher layer's with no code, and how an error keeps
the one beneath it as its `source`, so nothing that went wrong is lost on the
way up. It pays off the promise U03 made about `DeviceError::Batch`.

## 1. Prerequisites

- U03, for `Box`, for walking a recursive value through `match`, and for the
  shape of `DeviceError::Batch`, which you met there "for the shape only".
- U06, because `#[from]` writes exactly the `impl From<A> for B` you wrote by
  hand there, and `?` is what calls it.
- U07, for `#[derive(thiserror::Error)]`, `#[error("...")]` with `{0}` and
  `{field}`, and `to_string()`.
- U05 is assumed throughout: `Option`, `Result`, `if let`, `ok_or`.

## 2. What trips people up

- **`#[from]` does two jobs, not one.** It writes the `From` conversion, so `?`
  can turn the lower error into this variant. It also marks the field as this
  error's **source**, the error underneath it. Removing it takes away both.
- **The source is not part of the message.** `to_string()` gives one layer's
  message and nothing else. The layers below are reached through a separate
  method, `source()`. If you also put `{0}` in the message, anything that
  prints the whole chain prints the lower message twice. Experiment D in
  section 5 shows it.
- **One `From` per type.** `?` picks the conversion from the error's type and
  nothing else. If two variants both said "turn a `PortError` into me", `?`
  would have no way to choose, so it is refused before it gets that far.
- **`source()` is invisible until you `use` it.** It is a method of the
  standard `Error` trait, and a trait's methods can only be called where the
  trait has been brought in with `use`. Without it the compiler says there is
  no method named `source`, and then suggests the fix.

## 3. Concept

The Rust Programming Language, the "Error Handling" chapter, section
"Recoverable Errors with `Result`". Reread the part on the `?` operator, in
particular the paragraph about the `from` function: that paragraph is this
whole unit in four sentences. Then the standard library documentation for
`std::error::Error`, and only its `source` method. Then the thiserror
documentation on docs.rs, the bullet points on `#[source]` and `#[from]`.

On "across crates". In `keyboard-cli` the two layers really are two crates:
`wh-proto` defines `FrameError`, `wh-device` defines `DeviceError` and depends
on `wh-proto`. The higher crate knows the lower one's error type, and never the
other way round. Your exercise keeps both layers in one crate, two enums in one
`lib.rs`, because splitting a workspace into crates that depend on each other is
U14. Nothing in this unit changes when the crates split: the `#[from]` line
reads the same, only the path to the type gets longer.

### The picture: a parcel inside a parcel

You drew errors as parcels in U03. Each error is a parcel with a note pinned to
the outside, and possibly another parcel inside it.

    ┌─ ApplyError::Batch ──────────────────────────────────────────────┐
    │ note: "step 2 of 4 failed; 2 value(s) already reached the board" │
    │                                                                  │
    │   ┌─ ApplyError::Port ──────────────────┐                        │
    │   │ note: "could not reach the board"   │                        │
    │   │                                     │                        │
    │   │   ┌─ PortError::Unplugged ─┐        │                        │
    │   │   │ note: "port unplugged" │        │                        │
    │   │   │ (nothing inside)       │        │                        │
    │   │   └────────────────────────┘        │                        │
    │   └─────────────────────────────────────┘                        │
    └──────────────────────────────────────────────────────────────────┘

- The note is the message: `to_string()`, from your `#[error("...")]`.
- `source()` opens the parcel and hands you the one inside, or `None` if it is
  empty.
- Reading every note from the outside in is "walking the chain". It is the
  same kind of recursive structure as U03's `Fault`, and you walk it the same
  way: keep opening until there is nothing inside.

Each note says what went wrong at its own level only. The outer one knows about
steps and progress, the middle one knows it could not reach the board, the
inner one knows the port was unplugged. Nobody repeats anybody else's note.

### New tools the exercise needs

Most of these are new. Two are not: "Every type converts into itself" is
U06's "A type converts from itself", and the `Error` trait was introduced in
U07. They are here because this unit builds directly on them.

**The `Error` trait and `source()`.** `std::error::Error` is the standard
library's trait for "this is an error" (a trait is a named set of methods a
type promises, as U06 said; U17 covers traits). `#[derive(thiserror::Error)]`
implements it for you. It has one method you need, `source()`, which returns
the error underneath, or `None`. For each variant, thiserror's version returns
the field marked as the source, or `None` if no field is marked.

To call `source()` you must bring the trait into scope at the top of the file:

    use std::error::Error;

Without that line, a call on a `&ApplyError` gets, word for word:

    error[E0599]: no method named `source` found for reference `&ApplyError` in the current scope

followed by a `help:` line that names the fix:

    help: trait `Error` which provides `source` is implemented but not in scope; perhaps you want to import it

A second error can follow it on a later `source()` call in the same function,
E0282, "type annotations needed": having lost track of the first call, the
compiler cannot work out what the next one is called on. Ignore it. The same
`use` line fixes both.

Your test module's `use super::*` brings the `use` in with everything else, so
you write it once.

**What `source()` hands back: `&dyn Error`.** Its return type is
`Option<&dyn Error>`. Read `&dyn Error` as "a reference to some error, of a
type this signature does not name". It has to be that loose: the source of an
`ApplyError::Port` is a `PortError`, the source of a `Batch` is another
`ApplyError`, so one variable walking down the chain must be able to hold
either. U18 explains `dyn`. On one you can call `to_string()` and `source()`,
which is everything the exercise needs, and you never have to write the type:
let the compiler infer it. In documentation and compiler messages it appears as
`&(dyn Error + 'static)`. Ignore the `+ 'static`, that is U12. For some error
`err`, one step down looks like this:

    if let Some(inner) = err.source() {
        println!("{inner}");     // the next parcel's note, one level down
    }

**`#[from]`.** Put it on the only field of a variant whose field has no name,
like `Io(...)` or your `Port(...)`. It does two things.
First, it writes the `From` conversion. For `keyboard-cli`'s
`StoreError::Io(#[from] std::io::Error)`, it writes, in effect:

    impl From<std::io::Error> for StoreError {
        fn from(source: std::io::Error) -> Self {
            StoreError::Io(source)
        }
    }

That is the U06 impl, and now `?` on a `Result<_, std::io::Error>` inside a
function returning `Result<_, StoreError>` compiles. Second, it marks the field
as the source, so `source()` on an `Io` error returns the `std::io::Error`.

The variant may hold nothing but that field. Add a second field and thiserror
refuses: `error: deriving From requires no fields other than source and
backtrace`. That makes sense: `from` is given only the lower error, so it
would have nothing to fill the other field with.

**Marking a source without `#[from]`.** Two ways, and neither writes a `From`:

- A field literally named `source` is the source automatically. That is why
  `DeviceError::Batch` needs no attribute on its `source: Box<DeviceError>`.
- `#[source]` on a field with any other name marks it.

A boxed error counts: `source()` on a `Batch` returns the error inside the box.

**Every type converts into itself.** The standard library provides
`From<T> for T` for every type, a conversion that hands back the same value. So
`?` on a `Result` whose error is already the right type still calls
`From::from`, and it changes nothing. That is why `?` works without any
`#[from]` when the types already match.

**`while let`.** Like `if let`, but it repeats for as long as the pattern
matches, and stops the first time it does not. It suits "keep going until there
is no next one": keep a variable holding the next item, and update it at the
end of each pass.

    let mut next = Some(3u32);
    while let Some(k) = next {
        println!("{k}");
        next = if k == 0 { None } else { Some(k - 1) };
    }
    // prints 3, 2, 1, 0, then stops because `next` is None

Walking an error chain is the same shape, with `source()` supplying the next
one. A recursive function, as in U03's `depth`, also works.

**Counting while you loop: `.iter().enumerate()`.** It hands you each element
together with its position, counting from 0. The `(i, x)` pattern takes the
pair apart into two names. As in U04's loops, `x` is a `&T`.

    let v = vec![10, 20, 30];
    for (i, x) in v.iter().enumerate() {
        println!("{i}: {x}");    // 0: 10, then 1: 20, then 2: 30
    }

If you keep your own counter instead and add 1 at the end of each pass, clippy
objects with `explicit_counter_loop` and suggests exactly this.

**A convenience for tests.** You will want `.unwrap_err()` from U07 to get the
error out of `apply_all`'s result before passing it to `chain`. And a
`Vec<String>` compares equal to a `vec!` of string literals, so
`assert_eq!(got, vec!["a", "b"])` works when `got` is a `Vec<String>`.

**How whole chains get printed.** `keyboard-cli`'s `main.rs` prints a failing
command's error with `{e:#}`, where `e` is the `anyhow` crate's error type,
which wraps any error. On that type, `{:#}` prints every note in the chain,
outermost first, joined by `: `. For the parcel above it prints:

    step 2 of 4 failed; 2 value(s) already reached the board: could not reach the board: port unplugged

On your own enum, `{:#}` does nothing special: it prints the top note alone.
The walking is anyhow's doing. You do not need anyhow in this unit. Your
`chain` function in step 7 collects the same notes into a `Vec<String>` instead
of joining them, and the rest of this brief calls any such thing a **chain
printer**: it prints every note, outermost first, joined by `: `.

## 4. Worked example

`~/projects/keyboard-cli`, read only. Quotes are from commit `392d0ac` on
`main`. If a file in front of you differs, `git show 392d0ac:<path>` shows it as
quoted.

**Do not open `crates/wh-proto/src/frame.rs`, and do not search the repository
for `FrameError`.** That file is U10's exercise, and several files besides it
spell out what `FrameError` contains. All you need here is that it is an error
enum defined in another crate.

### The join: `#[from]` across a crate boundary

`crates/wh-device/src/transport.rs`, inside `pub enum DeviceError`:

    #[error("protocol error: {0}")]
    Frame(#[from] wh_proto::frame::FrameError),

`wh_proto::frame::FrameError` reads as "the type `FrameError`, in module
`frame`, in crate `wh_proto`" (modules are U13). This one attribute is the whole
bridge between the two crates. Any function in `wh-device` that returns
`Result<_, DeviceError>` can put `?` after a call that fails with a
`FrameError`, and the error arrives as `DeviceError::Frame(...)` with the
original inside it as its source.

No function in `wh-device` at this commit actually does that with `?`, so for
`?` at work, read a second `#[from]` in another crate,
`crates/wh-config/src/store.rs`:

    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),

and, further down the same file, in `Store::load_backup`:

    None => self.list_backups()?.pop().ok_or(StoreError::NoBackups)?,
    ...
    let text = fs::read_to_string(&p)?;

`fs::read_to_string` fails with a `std::io::Error`, the function returns
`Result<_, StoreError>`, and the `?` turns one into the other through the impl
`#[from]` wrote. Nothing on that line says so. Section 6 asks about the other
two `?`s.

### The progress report: `Batch`

The last variant of `DeviceError`, with the comment and attribute above it:

    // `source` isn't interpolated into the message: thiserror wires it into
    // `Error::source()`, and `main.rs`'s anyhow `{e:#}` already walks that chain, so the
    // cause text would otherwise print twice.
    #[error(
        "batch failed at frame {index} of {total}; {applied} frame(s) already reached the device"
    )]
    Batch {
        index: usize,
        total: usize,
        applied: usize,
        source: Box<DeviceError>,
    },

Three things to see.

- The field is named `source`, so thiserror makes it the source with no
  attribute. `#[from]` would be wrong here: a `Batch` needs `index`, `total`
  and `applied`, which a bare `From` could never fill in.
- The message deliberately leaves the source out, and the comment says why: the
  chain printer in `main.rs` already prints it.
- `applied` is the point of the whole variant. It is built in
  `roundtrip_many`, in `crates/wh-device/src/session.rs`. **Do not open that
  file for this unit:** other parts of it name what is inside `FrameError`.
  Everything you need is quoted here, the whole function:

      /// Send frames one at a time, one matched reply each. On failure, reports how many
      /// frames already reached the device so the caller can tell the user whether to
      /// restore from backup.
      pub fn roundtrip_many(&mut self, reqs: &[[u8; 64]]) -> Result<Vec<Vec<u8>>, DeviceError> {
          let total = reqs.len();
          let mut out = Vec::with_capacity(total);
          for (index, req) in reqs.iter().enumerate() {
              match self.roundtrip(req) {
                  Ok(payload) => out.push(payload),
                  Err(source) => {
                      return Err(DeviceError::Batch {
                          index,
                          total,
                          applied: index,
                          source: Box::new(source),
                      })
                  }
              }
          }
          Ok(out)
      }

  `self.roundtrip(req)` sends one frame and waits for its reply. Every frame
  that got an `Ok` before the failure has reached the device, which is why
  `applied` is `index`. (`Vec::with_capacity` is `Vec::new` with room set
  aside in advance.)

  Frames are writes to a real keyboard's memory. If frame 3 of 5 fails, frames
  0, 1 and 2 have already changed the board. The error says so, in numbers,
  because what the user should do next depends on it.

### Naming both sides: `KeysetKindMismatch`

Higher up the same enum:

    /// A caller passed membership or an index for the wrong keyset kind, e.g. an actuation
    /// point `Membership` into `vendor_global_rt`, or an index allocated from one counter written
    /// through a `plan` for the other. A caller error, caught before any frame is sent, not
    /// anything the device said.
    #[error("keyset kind mismatch: expected {expected:?}, got {found:?}")]
    KeysetKindMismatch {
        expected: KeysetKind,
        found: KeysetKind,
    },

`KeysetKind` is a two-variant enum, `Ap` and `Rt`, defined in `wh-proto`'s
`cmds.rs`. That is all you need from that file, so leave it shut: it uses
functions and types from `frame.rs`, which U10 asks you to write blind. `{expected:?}` is `{expected}` printed with `Debug` instead of
`Display`, the same `:?` as U03's `format!("{:?}", ...)`. A real message reads
`keyset kind mismatch: expected Ap, got Rt`. It names both sides, not just that
they differed, and the doc comment records that nothing reached the device.

What makes these good examples: each error tells the user what state their
hardware is in. "Already reached the device" and "caught before any frame is
sent" are the two answers to the question a user asks first when a write fails.

## 5. Exercise

Requirements, each with examples of what it must do. The examples tell you
what to build, not how.

The story: a pretend board with 4 slots, and a pretend port that sends one
value at a time. The low layer is the port and its error, `PortError`. The high
layer applies values to the board, with its own error, `ApplyError`, which
wraps `PortError`. Nothing here touches a real device.

1. **The crate.** `cargo new --lib units/u08-layered-errors`, inheriting the
   edition from the workspace. Then, from the root, as in U07:

       cargo add -p u08-layered-errors thiserror@1

   Everything goes in `src/lib.rs`.

2. **`PortError`.** An enum with two variants. It derives `Debug`, `PartialEq`
   and `thiserror::Error`.

   | Variant | Holds | Message (`to_string()`) |
   |---|---|---|
   | `Unplugged` | nothing | `port unplugged` |
   | `Stalled` | one `u8`, the value being sent | `port stalled sending 250` (for `Stalled(250)`) |

3. **`send`.** A free function. It takes one `u8` and returns a `Result` whose
   `Ok` holds nothing (`()`) and whose error is a `PortError`.

   | Call | Returns |
   |---|---|
   | `send(0)` | `Err(PortError::Unplugged)` |
   | `send(1)` | `Ok(())` |
   | `send(7)` | `Ok(())` |
   | `send(249)` | `Ok(())` |
   | `send(250)` | `Err(PortError::Stalled(250))` |
   | `send(255)` | `Err(PortError::Stalled(255))` |

   So 0 fails, 250 and above stall, everything else goes through.

4. **`ApplyError`.** An enum with three variants. It derives `Debug`,
   `PartialEq` and `thiserror::Error`.

   | Variant | Holds | Message (`to_string()`) |
   |---|---|---|
   | `Port` | one `PortError`, with `#[from]` | `could not reach the board` |
   | `Mismatch` | named fields `expected` and `found`, both `usize` | `expected 4 values, got 3` (for expected 4, found 3) |
   | `Batch` | named fields `index`, `total`, `applied` (all `usize`) and `source`, a boxed `ApplyError` | `step 2 of 4 failed; 2 value(s) already reached the board` (for index 2, total 4, applied 2) |

   Neither `Port` nor `Batch` puts its source into its own message. The source
   is reached through `source()`, never through the note.

5. **`apply_one`.** A free function. It takes one `u8` and returns a `Result`
   whose `Ok` holds nothing and whose error is an `ApplyError`. It calls `send`
   and uses `?` on the result. Your file must contain no hand-written `impl
   From`: the conversion comes from `#[from]` alone.

   | Call | Returns |
   |---|---|
   | `apply_one(7)` | `Ok(())` |
   | `apply_one(0)` | `Err(ApplyError::Port(PortError::Unplugged))` |
   | `apply_one(251)` | `Err(ApplyError::Port(PortError::Stalled(251)))` |

6. **`apply_all`.** A free function. It takes a slice of `u8` that it only
   reads, and returns a `Result` whose `Ok` holds nothing and whose error is an
   `ApplyError`. The rules, in order:
   - The board has exactly 4 slots. If the slice does not hold exactly 4
     values, return `Mismatch` with `expected` 4 and `found` the slice's
     length, **before sending anything**.
   - Otherwise apply the values one at a time, in order, with `apply_one`.
   - At the first failure, stop, and return a `Batch`: `index` is the failing
     value's position counting from 0, `total` is 4, `applied` is how many
     values went through before it, and `source` is the failure from
     `apply_one`, boxed. Values after the failing one are never sent.

   Counting from 0 makes `index` and `applied` the same number. That is the
   same choice `roundtrip_many` makes, and section 6 asks about it.

   | Slice holds | Returns | Message of the error |
   |---|---|---|
   | 1, 2, 3, 4 | `Ok(())` | |
   | 1, 2, 3 | `Err(ApplyError::Mismatch { expected: 4, found: 3 })` | `expected 4 values, got 3` |
   | 0 | `Err(ApplyError::Mismatch { expected: 4, found: 1 })` | `expected 4 values, got 1` |
   | nothing (empty) | `Err(ApplyError::Mismatch { expected: 4, found: 0 })` | `expected 4 values, got 0` |
   | 1, 2, 0, 4 | `Err(ApplyError::Batch { index: 2, total: 4, applied: 2, source: Box::new(ApplyError::Port(PortError::Unplugged)) })` | `step 2 of 4 failed; 2 value(s) already reached the board` |
   | 0, 0, 0, 0 | `Err(ApplyError::Batch { index: 0, total: 4, applied: 0, source: Box::new(ApplyError::Port(PortError::Unplugged)) })` | `step 0 of 4 failed; 0 value(s) already reached the board` |
   | 1, 2, 3, 250 | `Err(ApplyError::Batch { index: 3, total: 4, applied: 3, source: Box::new(ApplyError::Port(PortError::Stalled(250))) })` | `step 3 of 4 failed; 3 value(s) already reached the board` |

   Row three is the one to think about: the 0 would fail at the port, but the
   length check comes first, so the result is a `Mismatch`, not a `Batch`.

7. **`chain`.** A free function. It takes a shared reference to an
   `ApplyError` and returns a `Vec<String>` holding every message in the
   chain, outermost first: the error's own message, then its source's, then
   that one's source's, until a layer has no source. This is where `source()`,
   `use std::error::Error` and `while let` from section 3 come in.

   | Error passed in | Returns |
   |---|---|
   | the error from `apply_all` on 1, 2, 0, 4 | `["step 2 of 4 failed; 2 value(s) already reached the board", "could not reach the board", "port unplugged"]` |
   | the error from `apply_all` on 1, 2, 3, 250 | `["step 3 of 4 failed; 3 value(s) already reached the board", "could not reach the board", "port stalled sending 250"]` |
   | `ApplyError::Port(PortError::Stalled(250))` | `["could not reach the board", "port stalled sending 250"]` |
   | `ApplyError::Mismatch { expected: 4, found: 3 }` | `["expected 4 values, got 3"]` |

   The first row is the parcel picture in section 3, read from the outside
   in. The last row is a parcel with nothing inside: one note.

8. **Tests.** At least one test per row below.

   | Test | Asserts |
   |---|---|
   | send rules | every row of the table under step 3 |
   | question mark converts | every row of the table under step 5 |
   | low messages | `to_string()` of `PortError::Unplugged` and `PortError::Stalled(250)`, as in step 2 |
   | high messages | `to_string()` of one value of each `ApplyError` variant, as in step 4 |
   | mismatch comes first | the three `Mismatch` rows under step 6, including the slice holding only 0 |
   | batch records progress | the three `Batch` rows under step 6, each compared whole with `assert_eq!` |
   | chain | every row of the table under step 7, plus: the chain from 1, 2, 3, 250 has length 3, and its last element is `port stalled sending 250` |

   **Why "question mark converts" is more than an answer check.** `apply_one`
   contains no conversion you can see, and your file has no `impl From`. So
   this test passing is the evidence that `#[from]` wrote one, and the
   `ApplyError::Port(...)` in the expected value shows which variant `?`
   picked. Experiment A takes `#[from]` away. Then no test line fails: the
   line that stops compiling is the `?` inside your own `apply_one`, because
   the conversion it relied on is gone.

   **Why "mismatch comes first" includes the slice holding only 0.** The other
   two rows would pass whichever check ran first. This one only passes if the
   length is checked before anything is sent, which is the promise
   `KeysetKindMismatch`'s doc comment makes: "caught before any frame is sent".

   Also check by hand: `grep -n "impl From" units/u08-layered-errors/src/lib.rs`
   prints nothing.

9. **Four experiments.** For each one, make the change, read the whole output,
   record what it asks for in `docs/critiques/u08.md`, then undo the change and
   check the tests pass again.

   **Experiment A**, no `#[from]`:
   1. Delete `#[from]` from the `Port` variant, leaving the `PortError` field.
   2. Run `cargo build`.
   3. Record: the error code, the first line of the error word for word, the
      line of your code it points at, and the text under the `^`. You should
      see `` `?` couldn't convert the error to `ApplyError` ``.
   4. Record the last `= note:` line. It says in one sentence what section 3
      said about `?` and `From`.

   **Experiment B**, two variants wrapping the same type:
   1. Add a fourth variant, `Link`, holding one `PortError` with `#[from]`, and
      message `link lost`.
   2. Run `cargo build`.
   3. Record: the first error has no `error[E....]` code. Write down its exact
      text, and say whether it came from the Rust compiler or from thiserror.
      (A missing code is not enough to tell: U07 showed that some compiler
      errors have none. Use U07's test instead: does the message talk about a
      thiserror attribute or derive?)
   4. A second error follows it. Record its code and say why it appears: what
      did thiserror not write, once it refused?
   5. In one sentence: if both variants had been allowed, which one should
      `send(0)?` inside `apply_one` have produced, and what would `?` have had
      to go on?

   **Experiment C**, a hand-written `From` beside `#[from]`:
   1. Keep `#[from]` on `Port`. Below the enums, write the `impl From<PortError>
      for ApplyError` you would have written in U06, building a `Port`.
   2. Run `cargo build`.
   3. Record: the error code, the first line word for word, and which line of
      your code each of its two labels points at.
   4. The error calls one of them "first implementation here" and points the
      other at your `#[derive(...)]` line. Record what that tells you about
      where `#[from]`'s impl comes from.

   **Experiment D**, the source printed twice:
   1. Change `Port`'s message to `could not reach the board: {0}`.
   2. Run `cargo test`.
   3. Record: which tests fail. Then, for the chain assertion on the error
      from `apply_all` on 1, 2, 0, 4, the `left:` line in full. (If an
      earlier assertion in the same test fails first, temporarily move that
      row to the top.) How many times does `port unplugged` appear in it?
   4. Compare with the comment above `DeviceError::Batch` in section 4. Which
      of `DeviceError`'s two wrapping variants, `Frame` and `Batch`, is written
      like your experiment, and which like your real code?

10. **Clean.** `cargo test`, `cargo clippy --all-targets` and `cargo fmt
    --check` all pass at the root.

## 6. Compare and critique

Put your two enums next to `DeviceError` in
`keyboard-cli/crates/wh-device/src/transport.rs`, and `roundtrip_many` as
quoted in section 4 (not in `session.rs` itself). Answer in
`docs/critiques/u08.md`:

1. `DeviceError::Frame`'s message is `protocol error: {0}`, and its field has
   `#[from]`. Suppose the `FrameError` inside has the message `X` and no
   source of its own, and nothing else is wrapped around the `DeviceError`.
   What does `main.rs`'s `{e:#}` print for it (section 3, "How whole chains
   get printed")? Your `Port` made the other choice. What does your
   `ApplyError::Port(PortError::Unplugged).to_string()` lose, printed on its
   own, that `DeviceError::Frame`'s keeps? (The doc comment on
   `DeviceError::Context` argues for keeping the whole story in one message.
   Read it once you have answered.)
2. In `roundtrip_many`, the loop is `for (index, req) in reqs.iter().enumerate()`
   and the failure arm sets `applied: index`. (a) If the very first frame of a
   batch of 5 fails, write out the exact message. (b) Its doc comment says the
   count is there "so the caller can tell the user whether to restore from
   backup". What would you tell the user for `0 frame(s)`, and what for
   `3 frame(s)`? (c) `index` and `applied` always hold the same number there,
   and in your `apply_all`. Why keep a field called `applied` at all, rather
   than writing `{index}` twice in the message?
3. `KeysetKindMismatch` has `expected` and `found`, and your `Mismatch` has the
   same two. (a) Suppose it were a variant with no fields and the message
   `keyset kind mismatch`. What could the user no longer find out from the
   message? (b) Your `Mismatch` is never the source of a `Batch`, and
   `KeysetKindMismatch` is checked "before any frame is sent". Why would
   wrapping either in a `Batch` be misleading? Say what a `Batch` message
   claims that would not be true.
4. In `Store::load_backup` (section 4) there are three `?`s. `list_backups()`
   returns `Result<Vec<PathBuf>, StoreError>`. `.pop()` gives an `Option`, and
   `.ok_or(StoreError::NoBackups)` turns it into `Result<PathBuf, StoreError>`.
   `fs::read_to_string` returns `Result<String, std::io::Error>`. The function
   returns `Result<(PathBuf, String), StoreError>`. For each `?`, say which
   `From` it calls: one that converts to a different type, or the one that
   hands back the same value ("Every type converts into itself" in section 3).
   Which line of `StoreError` makes the third one compile?

## 7. Self-check

Answer without looking. Each question is about the snippet above it. Where a
snippet uses `PortError`, `ApplyError`, `send` or `apply_all`, it means yours.

1. Given:

       fn first(v: &[u8]) -> Result<u8, PortError> {   // line 1
           send(v[0])?;                                 // line 2
           Ok(v[0])
       }
       fn outer(v: &[u8]) -> Result<u8, ApplyError> {   // line 5
           let n = first(v)?;                           // line 6
           Ok(n)
       }

   (a) What does `outer(&[0])` return? Write the value out in full.
   (b) The `?` on line 2 and the `?` on line 6 both call a `from` function.
   Which one changes the error's type, and which hands back the same value?
   (c) Delete `#[from]` from your `Port` variant. Apart from your own
   `apply_one`, which line of this snippet fails, and with which error code?

2. Given:

       #[derive(Debug, thiserror::Error)]
       enum Outer {
           #[error("save failed: {0}")]
           Save(#[from] PortError),
       }
       let e = Outer::Save(PortError::Unplugged);

   (a) What does `e.to_string()` return?
   (b) What does a chain printer (section 3: every layer's message, outermost
   first, joined by `: `) print for `e`?
   (c) Replace `Save(#[from] PortError)` with `Save(PortError)` and leave the
   message alone. What does `e.source()` return now, and what does the chain
   printer print?

3. Given:

       #[derive(Debug, thiserror::Error)]
       enum Top {
           #[error("a")] A { source: PortError },
           #[error("b")] B { cause: PortError },
           #[error("c")] C { #[source] cause: PortError },
       }

   For each of `A`, `B` and `C` holding `PortError::Unplugged`, does
   `.source()` return `Some` or `None`? For each `Some`, say what made that
   field the source.

4. Given:

       use std::error::Error;                                       // line 1
       let e = ApplyError::Batch { index: 0, total: 4, applied: 0,
           source: Box::new(ApplyError::Port(PortError::Unplugged)) };
       let mut n = 0;
       let mut cur = e.source();
       while let Some(x) = cur { n += 1; cur = x.source(); }

   (a) What is `n` when the loop ends?
   (b) How many elements does your `chain(&e)` return? Why is it one more than
   `n`?
   (c) Delete line 1, in a file with no other `use std::error::Error;`.
   What is the code of the first error, and on which method call? (A
   second, follow-on error comes after it; section 3 says which.)

5. Given:

       let a = apply_all(&[5, 0, 250, 9]);
       let b = apply_all(&[5, 0, 250]);
       let c = apply_all(&[5, 6, 7, 8]);

   (a) Which variant is `a`, and what are its `index`, `applied` and the
   variant inside its box? Was 250 ever sent?
   (b) What is `a`'s error's message?
   (c) Which variant is `b`, and how many values reached the board before it
   was returned?
   (d) What is `c`?
