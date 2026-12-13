# U03 Box and the heap

<!-- pointers: DeviceError, Batch, Box<DeviceError>, roundtrip_many, Box::new(source) -->

Phase 1. A `Box` is an owning pointer: one owner, the value on the heap, freed
when the box goes out of scope. This unit is short. Its job is to make
`Box<...>` readable before U08 and U18 lean on it.

## 1. Prerequisites

U02. A box is owned and moved like any other value that is not `Copy`, so moves
have to be solid first. U01, for reading `match`.

## 2. Coming from Go

What transfers: this is `type Node struct { next *Node }`. A type that contains
itself has no fixed size, so the inner one has to sit behind a pointer. Rust
says the same thing and adds who owns it.

What misleads:

- **In Go you do not choose the heap.** You write `&Node{}` or `new(Node)` and
  the compiler's escape analysis decides where the value lives. In Rust a value
  lives on the stack, inside whatever holds it, unless you put it somewhere
  else. `Box::new(value)` is how you say "on the heap, please".
- **A Go pointer can be copied freely and every copy is equal.** A `Box` cannot.
  It is the single owner of what it points to, so `let b = a;` moves the box and
  `a` is finished, exactly as with a `String` in U02.
- **Nobody collects it later.** When the box goes out of scope, the value it
  points to is dropped and the heap memory is released, there and then.
- **A Go pointer can be `nil`.** A `Box` always points at a real value. "Maybe
  a box" is a different type, and that is U05.

## 3. Concept

The Rust Programming Language, the "Smart Pointers" chapter, section "Using
`Box<T>` to Point to Data on the Heap". Read that section and stop. The rest of
the chapter comes back in U21 and U22.

What to watch for:

- A `Box<T>` is one pointer wide, whatever `T` is. That is the whole trick
  behind recursive types: the compiler needs to know the size of every type,
  and "one pointer" is a size where "myself, plus more" is not.
- You mostly use a box as if it were the value. Method calls and field access
  go straight through it, so you rarely write the `*`.
- A box owns its value, which gives it one power a reference does not have. In
  U02, `let mine = *addr;` through a reference to a type that is not `Copy`
  was refused with E0507. Through a box it is allowed: `let mine = *the_box;`
  moves the value out and uses the box up. The owner can give the thing away.
  Someone who only has the address cannot.

## 4. Worked example

`~/projects/keyboard-cli`, read only. Two short reads.

### The field

`crates/wh-device/src/transport.rs`, the last variant of `pub enum DeviceError`:

    Batch {
        index: usize,
        total: usize,
        applied: usize,
        source: Box<DeviceError>,
    },

A `DeviceError` that holds another `DeviceError`. Without the box this is a
type that contains itself, and the compiler rejects it:

    error[E0072]: recursive type `Fault` has infinite size

(That is the message from the exercise type in section 5, which has the same
shape.) With the box, the `Batch` variant holds three `usize` values and one
pointer, and the inner error sits on the heap.

Read it for the shape only. Why that error carries a `source` at all, what the
`#[error(...)]` line and the comment above it are saying, and what `#[from]`
does on the `Frame` variant higher up, are all U08.

What makes it a good example: it is the smallest honest use of `Box` there is.
No cleverness, one field, and the reason for it is forced by the type.

Below the enum in the same file there is an `impl Transport for Box<dyn
Transport>`. That is a box doing a second, different job, and it is U18. Skip
it for now.

### Where the box is made

`crates/wh-device/src/session.rs`, inside `roundtrip_many`. Read only the
`Err(source) => { ... }` arm:

    return Err(DeviceError::Batch {
        index,
        total,
        applied: index,
        source: Box::new(source),
    })

`Box::new(source)` takes `source` by value. That is a move, straight out of
U02: the error that was in the variable `source` is now owned by the box, and
the box is owned by the new `Batch` error. One owner at every step, and when
the `Batch` error is eventually dropped the inner error goes with it.

## 5. Exercise

Requirements only. Work it out from them.

Start with `cargo new --lib units/u03-box`, inheriting the edition from the
workspace.

1. Define an enum `Fault` with three variants: `Timeout`, `Busy`, and `Step`.
   `Step` has two named fields: an `index` of type `usize` and a `source` that
   is another `Fault`. Write `source` with the plain type `Fault` first. Read
   the error and the compiler's suggestion, then fix it.
2. Make `Fault` printable with `{:?}` and comparable with `==`, so tests can
   use `assert_eq!` on it.
3. A method `wrap` that takes `self` by value and an `index`, and returns a
   `Step` whose source is the fault it was called on.
4. A method `depth` that takes `&self` and returns how many `Step` layers there
   are before a `Timeout` or `Busy` is reached. A bare `Timeout` has depth 0.
   (`&self` means the method only looks and the caller keeps the value. U04 is
   the full story.)
5. A method `into_root` that takes `self` by value and returns the innermost
   fault, the one that is not a `Step`.
6. Tests, at least these:
   - a fault wrapped twice has depth 2, and its root equals the fault you
     started with;
   - a bare `Busy` has depth 0 and is its own root;
   - `std::mem::size_of::<Box<Fault>>()` equals `std::mem::size_of::<usize>()`;
   - a `Box` around a `[u8; 4096]` is also the size of one `usize`, while the
     array itself is 4096 bytes.
7. One experiment, recorded in `docs/critiques/u03.md` with the error code:
   make a `Box` holding a `Fault`, assign it to a second variable, then try to
   use the first. Compare the message with the one you recorded in U02.
8. `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` all clean
   at the root.

`depth` and `into_root` both want a `match` and both call themselves. If the
compiler objects to how you reach `source` inside the match, read what it says
about the type it found. It is telling you whether you are holding a box, a
reference to a box, or the fault itself.

## 6. Compare and critique

Put your `Fault` next to `DeviceError::Batch` in
`keyboard-cli/crates/wh-device/src/transport.rs` and the `Box::new(source)`
line in `Session::roundtrip_many`, and answer in `docs/critiques/u03.md`:

1. `Batch` is the only variant of `DeviceError` that needs a box. Several
   others hold a `String`. Why does a `String` field not make the type
   infinitely large? Where do a string's bytes live?
2. Your `wrap` and their `Box::new(source)` both move a value onto the heap.
   What did each caller have before the call that it no longer has after?
3. Print `std::mem::size_of::<Fault>()` from a test (run
   `cargo test -- --nocapture` to see it). Is it bigger or smaller than you
   expected? Every `Fault` is that size, including a bare `Timeout`. What is
   the cost of a rare, large variant, and how does boxing a field change it?
4. Your `into_root` takes `self`. Could it take `&self` and still return a
   `Fault` by value? What would it have to do instead of moving?

## 7. Self-check

Answer without looking. Each question is about the snippet above it.

1. Given:

       enum Fault {
           Timeout,
           Step { index: usize, source: Fault },
       }

   (a) What error code does the compiler give?
   (b) The compiler needs a fixed size for `Fault`. Try to write it out: the
   size of `Step` is the size of a `usize` plus the size of a ____. Why does
   that sum never finish?
   (c) Change the field to `source: Box<Fault>`. How big is that field now,
   whatever `Fault` turns out to contain?

2. Given:

       fn make() {
           let b = Box::new([0u8; 4096]);
           let c = b;
       }                     // point 1

   (a) After the second line, which variable owns the 4096 bytes?
   (b) At point 1, how many times are those bytes freed, and through which
   variable?
   (c) In Go, `p := &[4096]byte{}` also puts them on the heap. When are they
   freed there, and who decides?

3. Given:

       let s = Label(String::from("hi"));
       let r = &s;
       let bx = Box::new(Label(String::from("yo")));
       let m1 = *r;          // line 4
       let m2 = *bx;         // line 5

   (a) One of lines 4 and 5 compiles and one gives E0507. Which is which?
   (b) What does `bx` have that `r` does not?
   (c) After line 5, can you still use `bx`?
