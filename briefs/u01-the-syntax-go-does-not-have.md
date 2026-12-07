# U01 The syntax Go does not have

<!-- pointers: unreachable!, ValueError, from_mm, is_finite, impl Um, from_value, TouchMode, SelectError, strip_prefix, usage_for_name -->

Phase 0. A decoder ring. The output of this unit is being able to read the
reference code, not being able to write anything.

There is no mirror exercise. Section 5 is a reading drill instead.

## 1. Prerequisites

U00. You need a sandbox you can paste a two-line snippet into and compile.

## 2. Coming from Go

Nothing in this unit transfers. Go has no macros, no attributes, no `?`, no
`impl` blocks, no `match` and no `if let`. That is the whole reason the unit
exists: six pieces of syntax stand between you and reading any file in
`keyboard-cli`, and none of them are guessable from Go.

Two of them will actively mislead you:

- `!` is three unrelated things, and only one of them is the boolean NOT you
  already know.
- `impl` comes in two forms, and only one of them is Go's `implements`.
  `impl Um { ... }` is where a type's own methods live, which in Go is the
  receiver on each function. `impl Transport for ReplayTransport { ... }` says
  a type implements a trait, which is the nearest thing Rust has to an
  interface. Go infers that second one; Rust makes you write it. This unit
  reads only the first form. U17 is the second.

## 3. Concept

The Rust Programming Language, by title rather than number since the numbering
drifts:

- "Enums and Pattern Matching", for `match` and `if let`.
- "Error Handling", the `?` section only. You are reading `?` at a glance here.
  U06 is the real unit.
- "Macros", in the advanced features chapter. Read enough to know a macro is
  code that writes code at compile time, and stop.
- The appendix on derivable traits, for what `#[derive(...)]` is doing.

What to watch for: attributes and macros both look like they are doing something
at runtime and neither is. They run at compile time and produce ordinary Rust,
which is why a `#[derive(Debug)]` costs nothing to use and why a missing one is
a compile error rather than a crash.

## 4. Worked example

Six short reads in `~/projects/keyboard-cli`. Every one of them is a few lines.

**Do not open `crates/wh-proto/src/frame.rs` in this unit, or in any unit
before U10.** That file is the flagship exercise and reading it early throws
the best thing in this guide away. Everything below is deliberately somewhere
else.

### `!` number one: macro invocation

`crates/wh-proto/src/keys.rs`, the final arm of the match inside
`builtin_group`:

    _ => unreachable!("BUILTIN_GROUPS and builtin_group's match are out of sync"),

`unreachable!` is a macro, not a function. The `!` is how you can tell. It takes
a format string like `println!` does, and reaching it panics.

### `!` number two: the never type

That same line is also the example for the second meaning. `unreachable!` has
type `!`, pronounced "never": the type of an expression that does not produce a
value because control flow leaves instead. That is why it type checks as the
last arm of a match whose other arms all return `Option<Vec<u8>>`. It does not
return an `Option`, it returns nothing at all, so it fits anywhere.

This repo has no function written as `-> !`, so the macro is the only place you
will meet it here.

### `!` number three: boolean NOT

`crates/wh-proto/src/value.rs`, first line of the body of `Um::from_mm`:

    if !mm.is_finite() {

The one you already know from Go.

### `#[...]`: attributes

Same file, immediately above `pub enum ValueError`:

    #[derive(Debug, thiserror::Error, PartialEq)]

and on each variant:

    #[error("{0}mm is out of range ({1}mm to {2}mm)")]

`#[derive(...)]` asks the compiler to write trait implementations for you.
`#[error(...)]` is not a language feature at all: it is `thiserror` reading its
own attribute and generating a `Display` implementation from that string.
`{0}`, `{1}` and `{2}` are the variant's fields by position. U07 and U20 come
back to this properly.

### `impl` blocks

Same file:

    impl Um {
        pub fn from_mm(...) -> ... { ... }
        pub fn to_mm(self) -> f64 { ... }
    }

Everything `Um` can do lives in a block attached to the type, rather than being
declared with a receiver on each function the way Go does it. Note `to_mm(self)`
takes `self` by value with no `&`. U02 is about why that is fine here and would
be a bug elsewhere.

### `match` and `if let`

`crates/wh-proto/src/cmds.rs`, inside `Mode::from_value`, ending:

    0x3 => TouchMode::Rt,
    0x4 => TouchMode::RtContinuous,
    n => TouchMode::Unknown(n),

Two things Go's `switch` does not do. It is exhaustive, so the compiler rejects
the function if some value could fall through unhandled. And the last arm both
matches everything left over and **binds** it to `n`, so the unhandled value is
carried forward rather than discarded.

For `if let`, `crates/wh-proto/src/select.rs`:

    if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {

and a few lines below, the same thing over a pair:

    if let (Some(a), Some(b)) = (usage_for_name(lhs), usage_for_name(rhs)) {

`if let` is a one-armed `match`: run this block if the value has this shape, and
bind the contents while you are in there. The second one destructures a tuple of
two `Option`s at once and only enters the block if both are `Some`.

### `?` at a glance

Same file:

    .map_err(|_| SelectError::BadHex(body.to_string()))?;

Read this as `if err != nil { return err }`. The `?` returns early on the error
case and unwraps on the success case. `map_err` converts the error type first.
That is the whole story for now and U06 is where it gets earned.

## 5. Exercise

No code. A reading drill, and it should take twenty minutes.

Open `crates/wh-proto/src/select.rs` and read it top to bottom. Do not try to
understand the key-selection grammar it implements. Instead, for every piece of
punctuation from section 4 that you meet, write one line in
`docs/critiques/u01.md` saying which of the six it is and what it is doing
there.

You are looking for roughly: several `if let`s, at least one `match`, a handful
of `?`s, one `#[derive(...)]` with `#[error(...)]` on the variants below it, and
one `impl` block. If you hit something that looks like none of the six, write
that down too. That list is the useful output of this unit, because it is the
list of things to ask about.

## 6. Compare and critique

Nothing to mirror, so this section is self-marking instead.

Go back over your list and mark anything you were unsure about. Then ask about
those specifically. "I do not know what `|_|` is" is a good question and is
exactly the kind this unit is meant to surface. The closure syntax, `&` and `*`,
lifetimes and turbofish are all things you will meet in `select.rs` that this
unit has deliberately not covered, and knowing you have not covered them is the
point.

## 7. Self-check

Answer without looking:

1. Give the three meanings of `!` and an example of each.
2. What is the difference between `#[derive(Debug)]` and `#[error("...")]`, in
   terms of who is doing the work?
3. In `n => TouchMode::Unknown(n)`, what would be lost by writing
   `_ => TouchMode::Unknown(0)` instead?
