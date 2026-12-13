# U03 Box and the heap

<!-- pointers: DeviceError, Batch, Box<DeviceError>, roundtrip_many, Box::new(source) -->

Phase 1. A `Box` is an owning pointer: one owner, the value on the heap, freed
when the box goes out of scope. This unit is short. Its job is to make
`Box<...>` readable before U08 and U18 lean on it.

## 1. Prerequisites

U02. A box is owned and moved like any other value that is not `Copy`, so moves
have to be solid first. U01, for reading `match`.

## 2. What trips people up

The core idea: a type that contains itself has no fixed size, so the inner one
has to sit behind a pointer. A `Box` is that pointer, and it also owns what it
points at.

- **A value stays where it is declared unless you move it.** A `let` inside a
  function puts the value in that function's own space, inside whatever holds
  it. `Box::new(value)` is how you say "on the heap, please".
- **A `Box` has exactly one owner.** `let b = a;` moves the box, and `a` is
  finished, exactly as with a `String` in U02. There is never a second box
  pointing at the same value.
- **Freeing is automatic and immediate.** When the box goes out of scope, the
  value it points to is dropped and the heap memory is released, there and
  then. Nothing comes along later to tidy up.
- **A `Box` is never empty.** It always points at a real value. "Maybe a box"
  is a different type, and that is U05.

## 3. Concept

The Rust Programming Language, the "Smart Pointers" chapter, section "Using
`Box<T>` to Point to Data on the Heap". Read that section and stop. The rest of
the chapter comes back in U21 and U22.

What to watch for:

- A `Box<T>` is one pointer wide, whatever `T` is. That is the whole trick
  behind recursive types: the compiler needs to know the size of every type,
  and "one pointer" is a size where "myself, plus more" is not.
- An enum's size is its largest variant plus a hidden **tag**. A variant's
  size is the sum of its fields. Every value of the enum also carries a small
  number recording which variant it is, because that is what `match` reads to
  pick an arm. The tag needs one byte, but it is usually padded out so the
  fields after it line up. So every value of the enum, even one of a variant
  with no fields, is as big as the biggest variant plus the tag. Section 6
  asks you to measure this.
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

Requirements, each with example calls and the result they must give. The
examples tell you what to build, not how. Work out the how.

Start with `cargo new --lib units/u03-box`, inheriting the edition from the
workspace.

1. **The enum.** Define `Fault` with three variants: `Timeout`, `Busy`, and
   `Step`. `Step` has two named fields: `index`, a `usize`, and `source`,
   which is another `Fault`. Write `source` with the plain type `Fault` first.
   Expected: the build fails with E0072, and a `help:` line suggests a fix.
   Read it, then apply it.

2. **Printable and comparable.** These must work:

   | Expression | Result |
   |---|---|
   | `format!("{:?}", Fault::Timeout)` | `"Timeout"` |
   | `Fault::Busy == Fault::Busy` | `true` |
   | `Fault::Busy == Fault::Timeout` | `false` |

   Note what `{:?}` prints once you have `wrap`: `Fault::Busy.wrap(4)` prints
   `Step { index: 4, source: Busy }`. The box does not show up in the output.

3. **`wrap`.** It takes `self` by value and an `index`. It returns a `Step`
   with that index, holding the fault it was called on.

   | Call | Returns |
   |---|---|
   | `Fault::Busy.wrap(4)` | a `Step` with index 4 and source `Busy` |
   | `Fault::Busy.wrap(1).wrap(7)` | a `Step` with index 7, whose source is a `Step` with index 1, whose source is `Busy` |

4. **`depth`.** It takes `&self` and counts the `Step` layers. (`&self` means
   the method only looks, and the caller keeps the value. U04 is the full
   story.)

   | Call | Returns |
   |---|---|
   | `Fault::Busy.depth()` | `0` |
   | `Fault::Timeout.wrap(3).depth()` | `1` |
   | `Fault::Busy.wrap(1).wrap(7).depth()` | `2` |
   | `Fault::Timeout.wrap(0).wrap(0).wrap(0).depth()` | `3` |

5. **`into_root`.** It takes `self` by value and returns the fault at the
   bottom: the one that is not a `Step`. Every `Step` layer and its index is
   thrown away.

   | Call | Returns |
   |---|---|
   | `Fault::Busy.into_root()` | `Fault::Busy` |
   | `Fault::Timeout.into_root()` | `Fault::Timeout` |
   | `Fault::Timeout.wrap(3).into_root()` | `Fault::Timeout` |
   | `Fault::Busy.wrap(1).wrap(7).into_root()` | `Fault::Busy` |

   The last row as a picture:

       Step { index: 7, source: ─┐ }
                                 ▼
                 Step { index: 1, source: ─┐ }
                                           ▼
                                         Busy      <- returned

   Because the method owns `self`, it can hand back the inner fault itself.
   No `.clone()` is needed anywhere.

6. **Tests.** At least one test per row below. Each row is one test.

   | Test | Asserts |
   |---|---|
   | wrapped twice | `Fault::Busy.wrap(1).wrap(7)` has depth 2, and its root equals `Fault::Busy` |
   | bare fault | `Fault::Busy` has depth 0, and its root equals `Fault::Busy` |
   | box size | `std::mem::size_of::<Box<Fault>>()` equals `std::mem::size_of::<usize>()` |
   | big box | `std::mem::size_of::<Box<[u8; 4096]>>()` equals `std::mem::size_of::<usize>()`, and `std::mem::size_of::<[u8; 4096]>()` equals `4096` |

   On this machine a `usize` is 8 bytes, so both box sizes are 8.

   **Why the two size tests exist.** They do not test your code, and testing
   the language itself is normally redundant: you would not write these in a
   real project. They are experiments that use the test runner, so that a
   claim in this brief is something you can see rather than take on trust.
   The claim: a `Box` is one address wide (the size of a `usize`), whatever
   is inside it.
   - **box size** shows why `Fault` compiles at all. A `Step` holds the
     address of the next fault, not the fault itself, so its size is fixed
     (8 for the index plus 8 for the box) however deep the chain goes.
     Without the box, the size would be "8 plus a whole `Fault`", which never
     finishes. That was the E0072 in step 1.
   - **big box** shows why boxing large values helps. A move copies the bytes
     of the value (U02). Moving the array copies 4096 bytes. Moving the box
     copies 8, and the array stays put on the heap. Both halves of the
     assertion are needed: the box is small, and the thing inside is big.

   Depth needs a fresh fault, because `into_root` uses the value up. Build
   it twice, or check depth before calling `into_root`.

7. **Experiment.** Record the outcome in `docs/critiques/u03.md`, then delete
   the lines.
   1. In a test, bind `Box::new(Fault::Busy)` to a variable `a`.
   2. Bind `a` to a second variable `b`.
   3. Use `a` again, for example in an `assert_eq!` against
      `Box::new(Fault::Busy)`.
   4. Record the error code, and the line the compiler marks with "value
      moved here".
   5. Compare that with what you recorded in U02 for a `Label` used after
      `char_count`. Same code or different?

8. **Clean.** `cargo test`, `cargo clippy --all-targets` and `cargo fmt
   --check` all pass at the root.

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
   `cargo test -- --nocapture` to see it). Work out where every byte comes
   from: each field of the largest variant, plus the tag described in section
   3. Every `Fault` is that size, including a bare `Timeout`. What is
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
   (c) Did you write any line that frees them? If not, who put the free
   there, and was that decided while the program runs or when it is compiled?

3. Given:

       let s = Label(String::from("hi"));
       let r = &s;
       let bx = Box::new(Label(String::from("yo")));
       let m1 = *r;          // line 4
       let m2 = *bx;         // line 5

   (a) One of lines 4 and 5 compiles and one gives E0507. Which is which?
   (b) What does `bx` have that `r` does not?
   (c) After line 5, can you still use `bx`?
