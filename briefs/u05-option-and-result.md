# U05 Option and Result

<!-- pointers: usage_for_name, TABLE, name_usage_roundtrip, check_group_name_usable, ValueError, OutOfRange, NotFinite, from_mm, from_mm_converts_and_bounds, from_mm_rejects_values_that_would_overflow_or_underflow_u16, best_effort_eprintln, SelectError, Unknown, suggestions -->

Phase 2. A value that might be missing has a different type from a value that
is always there. `Option<u8>` is "maybe a byte" and `u8` is "a byte", and the
compiler will not let you use the first where the second is wanted until you
have said what happens when it is missing. `Result` is the same idea with a
reason attached: either the value, or an error saying why there is no value.

## 1. Prerequisites

U01, for `match`, `if let`, `#[derive(...)]` and the never type `!`. U02, for
`String` and moves. U04, for slices, `Vec`, looping over `&v`, and `as`.
U03, for the enum tag, `Box`, and its `Fault` enum, which section 3 and the
self-check reuse.

## 2. What trips people up

One picture carries the unit. An `Option<u8>` is a parcel. `Some(41)` is a
parcel with 41 inside. `None` is an empty parcel. A `Result` is a parcel that
is never just empty: `Ok(v)` has the value inside, and `Err(e)` has a note
inside explaining why there is no value. Before you can use what is in a
parcel you have to open it, and opening it means saying what you will do if
it turns out to be empty.

- **There is no null.** A `u8` is always a real byte, a `String` is always a
  real string, and nothing in Rust can be "nothing" unless its type says so.
  That is why a function that might not find anything returns an `Option`:
  the possibility of nothing is written in the signature, where every caller
  can see it.
- **The parcel is not the thing inside.** You cannot store an `Option<u8>` in
  a `u8` variable, add 1 to it, or compare it with `<` against a `u8`.
  Storing it is E0308, "expected `u8`, found `Option<u8>`". The `+` is
  refused with E0369. The `<` is E0308 the other way round, "expected
  `Option<u8>`, found `u8`", because the compiler assumes the `Option` was
  right and the number was wrong. You open the parcel first. Experiment A in
  section 5 shows it.
- **`.unwrap()` opens the parcel without looking.** If it is empty, the
  program panics. That is fine in a test, and fine when the program itself
  guarantees the parcel is full. On input a user typed, it is a crash
  waiting for a typo.
- **Errors are values, and the compiler watches them.** An `Err` is not
  thrown anywhere. It is returned like any other value, and if you call a
  function that returns a `Result` and do nothing with it, the compiler
  warns you. Experiment C shows the warning.

Which one to return: an `Option` when "not there" needs no explanation (a
lookup that found nothing), and a `Result` when there is more than one way
to fail, or the caller needs to know which way it was.

## 3. Concept

The Rust Programming Language:

- The "Enums and Pattern Matching" chapter, section "Defining an Enum", the
  part titled "The `Option` Enum and Its Advantages Over Null Values". Then
  "The `match` Control Flow Construct", the part on matching with
  `Option<T>`.
- The "Error Handling" chapter, section "Recoverable Errors with `Result`".
  Read up to the end of "Shortcuts for Panic on Error: `unwrap` and `expect`"
  and stop before "Propagating Errors": that part is `?`, which is U06. Skip
  any example containing `|error|` or `|...|`: those are closures, which are
  U05b, and nothing here needs them.

What to watch for:

- `Option` and `Result` are not special. They are ordinary enums from the
  standard library, written roughly like this:

      enum Option<T> { None, Some(T) }
      enum Result<T, E> { Ok(T), Err(E) }

  The angle brackets work as in `Vec<u16>` and `Box<Fault>`: `Option<u8>` is
  an `Option` whose `Some` holds a `u8`, and `Result<Um, ValueError>` is a
  `Result` whose `Ok` holds a `Um` and whose `Err` holds a `ValueError`.
  `Some`, `None`, `Ok` and `Err` can be written without the `Option::` or
  `Result::` in front.
- Because they are enums, everything from U01 and U03 applies. `match` on
  them is exhaustive, and every value carries a tag saying which variant it
  is.
- `{:?}` prints them almost as you would write them: `Some(43)`, `None`,
  `Err(UnknownKey)`. Two differences. The enum's name is left off a variant,
  so `Err(BindError::UnknownKey)` prints as `Err(UnknownKey)`. And numbers
  print in decimal, so the hex value `0x2B` prints as `43`.

### The size of "maybe"

U03 ended with "'Maybe a box' is a different type, and that is U05". Here it
is.

- `Option<u8>` is 2 bytes. Every one of the 256 values of a `u8` is a real
  byte, so there is no value left over to mean "nothing". The `Option` needs
  its own tag byte beside the `u8`, exactly as U03's enums did.
- `Option<Box<Fault>>` is 8 bytes, the same as a `Box<Fault>`. A box always
  points at a real value, so its address is never zero. Rust uses the
  address zero to mean `None`, and needs no tag at all.

So "maybe a box" is how you write a box that might be absent, and it costs
nothing over a box.

### New tools the exercise needs

**Opening the parcel with `match`.** Each arm names a variant, and a name in
brackets binds what is inside. `u8::checked_add` is a real standard function
that returns `None` instead of overflowing, so it makes a good example:

    match 200u8.checked_add(x) {
        Some(s) => println!("fits: {s}"),
        None => println!("overflow"),
    }

With `x` as 50 this prints `fits: 250`. With 100 it prints `overflow`.

**An arm that leaves the function.** An arm can `return` instead of
producing a value. `return` has the never type `!` from U01, which fits
anywhere, so the other arms decide what the `match` is worth. Inside a
function that returns a `u8`:

    let sum = match 200u8.checked_add(x) {
        Some(s) => s,          // the match is worth s, and `sum` gets it
        None => return 0,      // leaves the whole function, returning 0
    };

**Opening it with `if let`.** When only one variant interests you. An `else`
block is allowed and runs for everything else:

    if let Some(s) = 200u8.checked_add(x) {
        println!("fits: {s}");
    } else {
        println!("overflow");
    }

**Patterns nest.** A pattern can look inside the variant inside the
variant. Using `Fault` from U03, wrapped in an `Option`:

    match maybe_fault {
        Some(Fault::Step { index, .. }) => index,
        Some(_) => 0,
        None => 99,
    }

Arms are tried from the top, and the first that matches wins. A catch-all
like `Some(_)` or `_` therefore goes after the arms it should not swallow.
An arm placed after a catch-all can never be reached, and the compiler warns
"unreachable pattern".

**The shortcuts.** Methods on `Option` and `Result` that open the parcel in
one call:

| Call | On `Some(v)` or `Ok(v)` | On `None` or `Err(e)` |
|---|---|---|
| `.unwrap()` | `v` | panics (messages below) |
| `.expect("why")` | `v` | panics, with your text in the message |
| `.unwrap_or(d)` | `v` | `d` |
| `.ok_or(e)`, on an `Option` only | `Ok(v)` | `Err(e)` |
| `.is_some()`, `.is_ok()` | `true` | `false` |
| `.is_none()`, `.is_err()` | `false` | `true` |

The panic messages, exactly as Rust prints them:

| Call | Panic message |
|---|---|
| `.unwrap()` on a `None` | ``called `Option::unwrap()` on a `None` value`` |
| `.unwrap()` on `Err(e)` | ``called `Result::unwrap()` on an `Err` value: `` followed by `e` printed with `{:?}` |
| `.expect("no code")` on a `None` | `no code` |
| `.expect("no code")` on `Err(e)` | `no code: ` followed by `e` printed with `{:?}` |

On a `Result`, both print the error with `{:?}`. That is why an error type
derives `Debug`: without it `.unwrap()` and `.expect()` on that `Result` do
not compile.

`.ok_or` is how an `Option` becomes a `Result`. It mostly earns its keep
alongside `?`, which is U06, and on its own clippy will steer you towards
`?`. In this unit, `match` the `Option` directly instead.

**Text: `&str` and matching on it.** A string literal such as `"esc"` has type
`&str`: a borrowed view of some text, the same idea as the `&[u16]` slices in
U04 but for characters. A parameter written `name: &str` accepts a literal
straight away, so `code_for("esc")` works. A `match` can compare a `&str`
against literals, arm by arm, with `_` for everything else. The comparison
is exact: `"ESC"` does not match `"esc"`. A slice of names is written
`&["esc", "tab"]`, as in U04. When you loop over one, each name arrives as a
reference to a `&str`, and you can pass it to a function that wants a `&str`
as it is: Rust follows the extra `&` for you.

**`format!`.** It works like `println!`, but instead of printing it hands you
the `String`: `format!("{n}ms")` with `n` as 300 gives `"300ms"`.

## 4. Worked example

One file in this section is quoted rather than opened: `crates/wh-cli/src/run.rs`.
Everything needed from it is below. Elsewhere in it, it calls functions from
`frame.rs`, which U10 asks you to write blind, so leave it shut.

`~/projects/keyboard-cli`, read only. Two functions, one of each kind, and a
few of their callers.

### Absence: `usage_for_name`

`crates/wh-proto/src/keys.rs`. At the top of the file is `TABLE`, a list of
pairs, a key name and its code, one per line:

    ("w", 0x1A),

Further down:

    pub fn usage_for_name(name: &str) -> Option<u8> {
        let n = name.to_ascii_lowercase();
        TABLE.iter().find(|(k, _)| *k == n).map(|&(_, u)| u)
    }

Read the signature first. "Give me a name, and I might give you a byte." The
second line of the body uses iterator methods and closures (the `|...|`
parts), which are U05b, straight after this unit. Read it in words: go
through `TABLE` looking for the first pair whose name equals `n`. `.find` hands back an `Option`
holding that pair, or `None` if no pair matched. `.map` turns `Some(pair)`
into `Some(code)` and leaves `None` as it is.

A `u8` has no spare value that could mean "no such key": any byte you picked
for that could be a real code. `Option<u8>` adds the "nothing" case beside
all 256 bytes, and the caller cannot forget it is there.

The test at the bottom, `name_usage_roundtrip`:

    assert_eq!(usage_for_name("w"), Some(0x1A));
    assert_eq!(usage_for_name("W"), Some(0x1A)); // case-insensitive
    assert_eq!(usage_for_name("f12"), Some(0x45));
    assert_eq!(usage_for_name("lshift"), Some(0xE1));
    assert_eq!(usage_for_name("nosuchkey"), None);

The found cases are compared with `Some(...)`, not with a bare number, and
the last line checks the empty parcel directly.

### Three callers, three ways to open it

Each caller opens the same parcel differently, and each choice says what
absence means there.

`crates/wh-proto/src/select.rs`, in `resolve`:

    if let Some(u) = usage_for_name(n) {

A name that is a key goes into this block with its code in `u`. A name that
is not falls through to the `else` branches below it, which try it as a group
instead. Absence here is not an error, just "try the next thing". At the end
of those branches, when nothing matched, the error message gets a hint:

    let hint = match suggestions(n).first() {
        Some(s) => format!(" (did you mean '{s}'?)"),
        None => String::new(),
    };

Another `match` on an `Option`: a close spelling if there is one, an empty
string if not.

`crates/wh-cli/src/run.rs`, in `check_group_name_usable`:

    if wh_proto::keys::usage_for_name(name).is_some()

This caller only needs to know whether the name is a key, not which code it
has, so `.is_some()` is all it asks.

`crates/wh-tui/tests/matrix.rs`, in a test:

    let space = wh_proto::keys::usage_for_name("space").expect("space must be in the key table");

In a test, a missing `space` means the table itself is broken, and the right
response is to stop loudly with a reason. That is what `.expect` is for.

### Failure with a reason: `Um::from_mm`

`crates/wh-proto/src/value.rs`, the error type and the constructor:

    #[derive(Debug, thiserror::Error, PartialEq)]
    pub enum ValueError {
        #[error("{0}mm is out of range ({1}mm to {2}mm)")]
        OutOfRange(f64, f64, f64),
        #[error("not a finite number")]
        NotFinite,
    }

and, inside `impl Um`:

    pub fn from_mm(mm: f64, min_mm: f64, max_mm: f64) -> Result<Self, ValueError> {
        if !mm.is_finite() {
            return Err(ValueError::NotFinite);
        }
        if mm < min_mm || mm > max_mm {
            return Err(ValueError::OutOfRange(mm, min_mm, max_mm));
        }
        let um = (mm * 1000.0).round();
        if !(0.0..=65535.0).contains(&um) {
            return Err(ValueError::OutOfRange(mm, min_mm, max_mm));
        }
        Ok(Um(um as u16))
    }

The `#[error(...)]` lines are thiserror writing a message for each variant
(U01 mentioned them; U07 explains them). For now, read `ValueError` as a plain
enum with two variants that derives `Debug` and `PartialEq`.

What to notice:

- **Two ways to fail, carrying different things.** `NotFinite` (the input was
  not an ordinary number: NaN or infinity) carries nothing, because there is nothing
  more to say. `OutOfRange` carries the value and both bounds, so whoever
  reports it can say exactly what was asked for and what was allowed.
- **Every failure leaves early with `return Err(...)`, and the one success is
  the last line, `Ok(Um(...))`.** The value at the end is only reached once
  every check has passed. The real caller, `mm` in
  `crates/wh-cli/src/run.rs`, hands any error straight on with `?`, which is
  U06.
- `(0.0..=65535.0).contains(&um)` asks whether `um` lies between 0.0 and
  65535.0, both ends included. Section 6 asks why that check is there.

The test `from_mm_converts_and_bounds`:

    assert_eq!(Um::from_mm(0.5, 0.0, 4.0).unwrap(), Um(500));
    assert_eq!(Um::from_mm(4.0, 0.0, 4.0).unwrap(), Um(4000));
    assert!(Um::from_mm(4.01, 0.0, 4.0).is_err());
    assert!(Um::from_mm(-0.1, 0.0, 4.0).is_err());
    assert!(Um::from_mm(f64::NAN, 0.0, 4.0).is_err());

`.unwrap()` in a test is fine: if it panics, the test fails, which is what
should happen. The `.is_err()` lines check that it failed. Section 6 asks
what they do not check.

### Throwing a `Result` away on purpose

`crates/wh-cli/src/run.rs` (quoted; see the note at the top of this section),
`best_effort_eprintln` with its doc comment:

    /// Writes one line to stderr, best-effort: a closed stderr (`wh ... 2>/dev/null`) must not
    /// panic over something merely informational. Unlike stdout writes across this crate, the
    /// `Result` is discarded rather than propagated. `pub(crate)` since `keyset.rs` calls it too.
    pub(crate) fn best_effort_eprintln(msg: &str) {
        let _ = writeln!(std::io::stderr(), "{msg}");
    }

Writing to stderr returns a `Result`, because the write can fail. `let _ =`
says "I have seen this `Result` and I am choosing to drop it", which silences
the warning from section 2. The doc comment just above the function gives the
reason: a closed stderr must not crash the program over a message that was
only informational. A deliberate discard, with the reason written beside it.
(`pub(crate)` means "public, but only inside this crate"; U13 covers it.)

What makes these good examples: the signatures alone tell you what can go
wrong. `usage_for_name` can find nothing. `from_mm` can fail in two named
ways, one of which tells you the numbers. You learn both without reading a
line of either body.

## 5. Exercise

Requirements, each with example calls and the result they must give. The
examples tell you what to build, not how.

Start with `cargo new --lib units/u05-option`, inheriting the edition from
the workspace.

1. **`code_for`.** A free function. It takes a key name and returns that
   key's code, or nothing if the name is not one of these four:

   | Name | Code |
   |---|---|
   | `"enter"` | `0x28` |
   | `"esc"` | `0x29` |
   | `"tab"` | `0x2B` |
   | `"space"` | `0x2C` |

   (These are the real codes. Check them against `TABLE` in `keys.rs`.)
   Names are matched exactly as written, with no lower-casing.

   | Call | Returns |
   |---|---|
   | `code_for("esc")` | `Some(0x29)` |
   | `code_for("space")` | `Some(0x2C)` |
   | `code_for("ESC")` | `None` |
   | `code_for("")` | `None` |
   | `code_for("f13")` | `None` |

2. **`known_codes`.** A free function. It takes a slice of names (several
   names at once, like the slice of `u16` that U04's `total` took, but each
   element is a `&str`) and returns a `Vec<u8>` holding the codes of the names
   that are known, in the order they appear. Unknown names are skipped.

   "Known" means `code_for` from step 1 returns `Some` for it: there is no
   second list of codes. Call `code_for` once per name, and use `if let`
   (section 3) to push the code only in the `Some` case.

   | Call | Returns |
   |---|---|
   | `known_codes(&["esc", "nope", "tab"])` | `vec![0x29, 0x2B]` |
   | `known_codes(&["tab", "tab"])` | `vec![0x2B, 0x2B]` |
   | `known_codes(&["nope", "ESC"])` | an empty `Vec` |
   | `known_codes(&[])` | an empty `Vec` |

3. **`code_or`.** A free function. It takes a name and a fallback code, a
   `u8`, and returns the name's code if it is known and the fallback if not.
   It returns a plain `u8`, not an `Option`. Write it once with `match`, then
   again with `.unwrap_or` from section 3, and keep the shorter one.

   | Call | Returns |
   |---|---|
   | `code_or("tab", 0)` | `0x2B` |
   | `code_or("nope", 0)` | `0` |
   | `code_or("nope", 0x2C)` | `0x2C` |

4. **`BindError`.** An enum with three variants:
   - `UnknownKey`, carrying nothing;
   - `ZeroDelay`, carrying nothing;
   - `TooSlow`, carrying two `u32` values: the delay that was asked for, then
     the maximum allowed.

   It derives `Debug` and `PartialEq`, and nothing else. No thiserror: the
   messages are written by hand in step 7.

5. **`Binding`.** A struct with two fields: a key's code, a `u8`, and a delay
   in milliseconds, also a `u8`. It derives `Debug` and `PartialEq`. To
   compare two `Result`s with `assert_eq!`, both the value type and the error
   type need those two derives, because a `Result` is compared and printed by
   comparing and printing what is inside it.

6. **`Binding::new`.** It takes a key name and a delay in milliseconds as a
   `u32`, and returns either a `Binding` or a `BindError`. The checks run in
   this order, and the first one that fails decides the error:
   1. The name must be known to `code_for`, or the error is `UnknownKey`.
   2. The delay must not be 0, or the error is `ZeroDelay`.
   3. The delay must be at most 50, or the error is `TooSlow` carrying the
      delay asked for and 50.

   | Call | Returns |
   |---|---|
   | `Binding::new("esc", 10)` | `Ok`, holding code `0x29` and delay `10` |
   | `Binding::new("enter", 50)` | `Ok`, holding code `0x28` and delay `50` (50 itself is allowed) |
   | `Binding::new("esc", 1)` | `Ok`, holding code `0x29` and delay `1` |
   | `Binding::new("nope", 10)` | `Err(BindError::UnknownKey)` |
   | `Binding::new("esc", 0)` | `Err(BindError::ZeroDelay)` |
   | `Binding::new("esc", 51)` | `Err(BindError::TooSlow(51, 50))` |
   | `Binding::new("esc", 300)` | `Err(BindError::TooSlow(300, 50))` |
   | `Binding::new("nope", 0)` | `Err(BindError::UnknownKey)` (the name is checked first) |

   The delay comes in as a `u32` and is stored as a `u8`. Once the checks
   have passed it is between 1 and 50, so `as u8` from U04 cannot lose
   anything. For the name check, `match` the result of `code_for` with an arm
   that returns early ("An arm that leaves the function", section 3).

7. **`report`.** A free function. It takes a name and a delay, calls
   `Binding::new` with them, and returns a `String` describing what happened.
   Use one `match` with an arm for `Ok` and a separate arm for each of the
   three errors ("Patterns nest", section 3). No catch-all arm.

   | Call | Returns |
   |---|---|
   | `report("esc", 10)` | `"bound with a 10ms delay"` |
   | `report("nope", 10)` | `"no such key"` |
   | `report("esc", 0)` | `"the delay must be at least 1ms"` |
   | `report("esc", 300)` | `"300ms is over the 50ms limit"` |
   | `report("nope", 0)` | `"no such key"` |

   In the first row, the 10 comes out of the `Binding`. In the fourth, the
   300 and the 50 both come out of the `TooSlow` error, not from the text of
   `report`. That is the point of an error variant that carries data.

8. **Tests.** One test per row below.

   | Test | Asserts |
   |---|---|
   | known names | `code_for("esc")` is `Some(0x29)` and `code_for("space")` is `Some(0x2C)` |
   | unknown names | `code_for("ESC")` and `code_for("")` are both `None` |
   | known codes | `known_codes(&["esc", "nope", "tab"])` is `vec![0x29, 0x2B]`, and `known_codes(&[])` is empty |
   | fallback | `code_or("tab", 0)` is `0x2B` and `code_or("nope", 0)` is `0` |
   | binding ok | `Binding::new("enter", 50)` equals `Ok` of a `Binding` with code `0x28` and delay `50` |
   | binding errors | the four `Err` rows from the table under step 6, each compared with `assert_eq!` against the exact variant |
   | report | the five rows from the table under step 7 |
   | unwrap on none | ``#[should_panic(expected = "called `Option::unwrap()` on a `None` value")]``, and the body calls `.unwrap()` on `code_for("nope")` |
   | expect on err | `#[should_panic(expected = "binding esc at 300ms: TooSlow(300, 50)")]`, and the body calls `.expect("binding esc at 300ms")` on `Binding::new("esc", 300)` |

   A reminder from U00: `#[should_panic]` flips a test around. The test
   passes only if its body panics, and with `expected = "..."` only if the
   panic message contains that text. Without the attribute these two would
   simply fail.

   **Why the two panic tests exist.** They do not test your code. They test
   what the standard library does when a parcel is opened without looking,
   so that the messages in section 3 are something you see rather than take
   on trust.
   - **unwrap on none** pins down that `.unwrap()` on a `None` is a crash,
     not a default value. If that is what happens in a test, it is what
     happens in a real program on a typo.
   - **expect on err** shows two things. Your own text comes first, which is
     why `.expect` with a reason beats a bare `.unwrap`. Then comes the error
     printed with `{:?}`, which is why `BindError` derives `Debug`, and why
     `TooSlow` carries its numbers: the panic message can say 300 and 50
     without anyone writing them down.

   The `expected` text is matched as a piece of the real panic message, so
   it must be copied exactly, backticks included.

9. **Three experiments.** For each one, write the lines, read the whole
   message, and record what each step asks in `docs/critiques/u05.md`. Then
   delete the lines.

   **Experiment A**, the parcel is not the thing:
   1. In a test, write `let c: u8 = code_for("esc");` followed by
      `assert_eq!(c, 0x29);`.
   2. Record: the error code, the "expected" and "found" types, and what the
      `help:` line suggests adding.
   3. Change the first line so it compiles, using any tool from section 3.
      Record which one you used, and what it would do if the name were
      `"nope"`.

   **Experiment B**, every case handled:
   1. Delete the `ZeroDelay` arm from the `match` in `report`.
   2. Record: the error code, and the exact pattern the compiler says is
      "not covered".
   3. Record what the `help:` line offers to write in its place.
   4. Put the arm back.

   **Experiment C**, an ignored `Result`:
   1. In a test, call `Binding::new("esc", 10);` on a line of its own,
      without storing the result.
   2. Run `cargo test`. Record: whether it is an error or a warning, its
      first line, and what the `help:` line suggests.
   3. Compare the suggestion with `best_effort_eprintln` in section 4.
      Record why `let _ =` is right there, and why it would be wrong in code
      that goes on to use the binding (say, code that stores it as the
      board's new setting).

10. **Clean.** `cargo test`, `cargo clippy --all-targets` and `cargo fmt
    --check` all pass at the root.

If you try `.ok_or(...)` followed by a `match` for the name check in step 6,
clippy will tell you to use `?` instead. That suggestion is correct, and it is
U06. For now, `match` on the `Option` directly.

## 6. Compare and critique

Four small coding tasks in your `u05-option` crate, each set against a piece of
`keyboard-cli` you have already met in section 4. Each ends with a short note
in `docs/critiques/u05.md`: one or two lines, not an essay. The code is the
answer; the note just says what it showed you.

Files to have open alongside, all safe to read in full:
`crates/wh-proto/src/keys.rs` (`usage_for_name`),
`crates/wh-proto/src/value.rs` (`ValueError`, `Um::from_mm` and its tests), and
`crates/wh-proto/src/select.rs` (`SelectError`).

**Task 1, an `Option` dressed as a `Result`.** `usage_for_name` returns an
`Option`, and `from_mm` returns a `Result`. Find out what a `Result` would add
to a lookup.

1. Add an enum `LookupError` with one variant, `NotFound`, carrying nothing.
   It derives `Debug` and `PartialEq`.
2. Add a free function `code_for_result`. It does what `code_for` does, but
   returns a `Result` whose error type is `LookupError`. Use `code_for` inside
   it.

   | Call | Returns |
   |---|---|
   | `code_for_result("esc")` | `Ok(0x29)` |
   | `code_for_result("nope")` | `Err(LookupError::NotFound)` |

3. One test asserting both rows.
4. **Note:** `ValueError` has two variants, so a caller of `from_mm` learns
   which way it failed. How many variants could `LookupError` sensibly have,
   and what does `Err(NotFound)` tell a caller that `None` did not?

**Task 2, an error that carries what went wrong.** Your `UnknownKey` carries
nothing, so `report("nope", 10)` can only say `no such key`. `ValueError::OutOfRange`
carries the value and both bounds, and `SelectError::Unknown` in `select.rs`
carries the name the user typed. Make yours do the same.

1. Change `UnknownKey` so it carries a `String`: the name that was not found.
2. Run `cargo test` and let the compiler walk you through every place that
   now breaks. `String::from(key)` makes the `String` from a `&str`. Keep going
   until everything compiles.
3. Change `report` so the unknown-key message names the key:

   | Call | Returns |
   |---|---|
   | `report("nope", 10)` | `"nope is not a key"` |
   | `report("nope", 0)` | `"nope is not a key"` (the name is still checked first) |
   | `report("", 10)` | `" is not a key"` (an empty name, then the text) |

4. Update the tests to match: the two `UnknownKey` rows in "binding errors"
   now compare against `UnknownKey` holding `String::from("nope")`, and the
   two `"nope"` rows in "report" expect the new text. Add the `""` row.
5. **Note:** list the error codes the compiler gave you in step 2, one line.
   Then look at `SelectError::Unknown` in `select.rs`: it carries two
   `String`s. Section 4 quoted where the second one comes from. What is it?

Keep this change. The self-check in section 7 is written against the
section 5 version, where `UnknownKey` carries nothing; answer it as if
nothing had changed.

**Task 3, what `as` does when the number does not fit.** One test, called
"casts", with these five rows:

| Assert | Equals |
|---|---|
| `300u32 as u8` | `44` |
| `256u32 as u8` | `0` |
| `50u32 as u8` | `50` |
| `100000.0f64 as u16` | `65535` |
| `-500.0f64 as u16` | `0` |

**Why this test exists.** It does not test your code. It pins down what `as`
really does, so the next question is about something you have watched happen
rather than been told. On whole numbers, `as` keeps only the bits that fit
(300 is 256 + 44, and the 256 does not fit in a `u8`). On a float, `as`
clamps to the nearest end instead.

**Note:** your `Binding::new` does `delay_ms as u8` with no check just
before it. `from_mm` does `um as u16` only after checking `um` against 0.0 to
65535.0, and `from_mm_rejects_values_that_would_overflow_or_underflow_u16`
has a comment saying why. Using the rows above, say in a line or two why
`from_mm` needs that second check and your `Binding::new` does not. (Hint:
who chooses the limits in each one?)

**Task 4, a test that lets the wrong error through.** Their
`from_mm_converts_and_bounds` checks its failures with `.is_err()`. Your
"binding errors" test compares against the exact variant. Plant a bug and see
which one notices.

1. Add a test, "zero is err", asserting `Binding::new("esc", 0).is_err()`.
   This is their style.
2. Plant a bug: in `Binding::new`, change the zero-delay branch to return
   `TooSlow` (with the delay and 50) instead of `ZeroDelay`.
3. Run `cargo test`. Record which tests fail and which pass.
4. Undo the bug, run `cargo test` again to see everything pass, and delete
   "zero is err".
5. **Note:** pick the line of `from_mm_converts_and_bounds` that checks
   `4.01`, and write the `assert_eq!` you would replace it with, comparing
   against the exact error. (`Um` already derives `Debug` and `PartialEq`,
   which is why `assert_eq!` works on it.)

## 7. Self-check

Answer without looking. Each question is about the snippet above it, and
uses your own `code_for`, `BindError` and `Binding` as they were at the end of
section 5, with `UnknownKey` carrying nothing (before task 2 of section 6).

1. Given:

       let c: u8 = code_for("esc");      // line 1
       let next = c + 1;                 // line 2

   (a) Which line does the compiler reject, and with which error code?
   (b) Remove the `: u8` from line 1, so it reads `let c = code_for("esc");`.
   Which line is rejected now, and what type does the compiler say is on the
   left of the `+`?
   (c) Name two tools from section 3 that would make line 1 give a `u8`, and
   say what each does when the name is `"nope"`.

2. Given:

       let a = code_for("tab");
       let b = code_for("TAB");
       let c = code_for("TAB").unwrap_or(0);
       let d = code_for("TAB").ok_or(BindError::UnknownKey);
       println!("{a:?} {b:?} {c} {d:?}");

   What does it print, exactly? (`0x2B` is 43.)

3. Given:

       use std::mem::size_of;
       println!("{}", size_of::<u8>());
       println!("{}", size_of::<Option<u8>>());
       println!("{}", size_of::<Box<u8>>());
       println!("{}", size_of::<Option<Box<u8>>>());

   (a) What are the four numbers, on this machine?
   (b) Why is the second one bigger than the first?
   (c) Why is the fourth one not bigger than the third?

4. Given:

       let msg = match Binding::new("esc", 300) {
           Ok(_) => "ok",
           Err(BindError::UnknownKey) => "unknown",
           Err(BindError::TooSlow(_, _)) => "too slow",
       };

   (a) Does it compile? If not, which error code, and which pattern does the
   compiler name?
   (b) Add `Err(_) => "bad",` as a new last arm. What is `msg`?
   (c) Move that `Err(_)` arm up to be the second arm instead. What is `msg`
   now, and what does the compiler warn about?

5. Given:

       let r = Binding::new("esc", 300);
       let b = r.expect("binding esc");

   (a) The second line panics. What is the panic message, exactly?
   (b) Remove `Debug` from `BindError`'s derive, leaving `PartialEq`. Which
   of these two lines stops compiling, and what does the first line of the
   error say the type is missing?
