# U06 The `?` operator

<!-- pointers: write_groups, StoreError, Io(#[from] std::io::Error), Json(#[from] serde_json::Error), Store::open, backup_sort_key, Selector::parse, BadHex -->

Phase 2. `?` goes after an expression that gives a `Result` (or an `Option`).
If the value is an `Err`, the whole function returns that error, right there.
If it is an `Ok`, `?` unwraps it and the line carries on with the value
inside. On the way out it also converts the error into the function's own
error type, and that conversion is an ordinary function call, `From::from`,
which you can write, read and break. U08 depends on that last part.

## 1. Prerequisites

U05, for `Result`, `Option`, `ok_or` and hand-written error enums. U01, for
`match` and for having read `?` once at a glance. U04, because the exercise
changes numbers in a `&mut [u16]`.

## 2. What trips people up

- **`?` returns from the whole function.** Not from the line, and not from the
  loop it sits in. A `?` inside a `for` loop that hits an `Err` ends the
  function, and every later turn of the loop never happens. Whatever the
  earlier turns already changed stays changed.
- **`?` only works where the function can hand the failure back.** In a
  function returning `Result`, `?` works on a `Result`. In a function returning
  `Option`, `?` works on an `Option`. It does not cross between the two on its
  own, and in a function returning nothing at all it does not work. All of
  these mistakes are the same error code, E0277, so read the message, not
  just the number. Section 3 lists them.
- **The error conversion is a real call, not magic.** `?` calls `From::from` on
  the error. If nobody has written a `From` that turns your inner error type
  into the function's error type, the line does not compile. When the two types
  are the same, it still calls `From::from`, and a conversion the standard
  library provides hands the value straight back unchanged.
- **`?` is not `unwrap`.** `unwrap` panics on the bad case and the program
  stops. `?` never panics: it returns the error to whoever called you, and they
  decide what to do.

## 3. Concept

The Rust Programming Language, the "Error Handling" chapter, section
"Recoverable Errors with `Result`". Read from "Propagating Errors" to the end
of the section, which covers "A Shortcut for Propagating Errors: The `?`
Operator" and "Where the `?` Operator Can Be Used". Skim the last part, where
`main` returns `Result<(), Box<dyn Error>>`: `Box<dyn ...>` is U18, and you do
not need it here.

### What `?` stands for

This line:

    let n = feed(sheets)?;

behaves exactly like this:

    let n = match feed(sheets) {
        Ok(v) => v,
        Err(e) => return Err(From::from(e)),
    };

Read the second arm slowly. The `return` leaves the enclosing function, not the
`match`. `From::from(e)` turns the error into whatever error type the function
declares in its own `-> Result<..., ...>`. The compiler picks the conversion
from that return type, which is why the same `?` can mean a different
conversion in a different function.

On an `Option`, in a function that returns `Option`, there is no error to
convert, so it is shorter:

    let x = v.get(2)?;

behaves exactly like:

    let x = match v.get(2) {
        Some(r) => r,
        None => return None,
    };

A picture for the whole unit: every `?` is an emergency exit next to a step on
a production line. If the step went fine, the part moves on to the next step.
If it went wrong, the part goes out through the exit, straight to the shipping
door, and none of the later steps ever see it. The `From::from` is the
relabelling desk by the shipping door: the part leaves in this function's own
packaging, whatever it was packed in when it failed.

### Traits, and writing `impl From<X> for Y`

A **trait** is a named set of methods that a type promises to have. U17 covers
traits properly. For now you need one trait and one way of using it.

You have already written one trait implementation: in U04, clippy's fix for
`new_without_default` had you write `impl Default for Inbox` with a
`fn default() -> Self` inside it. That is the shape. `Default` is the trait,
`Inbox` is the type making the promise, and `default` is the one method the
promise is about. Inside an `impl`, `Self` means the type the `impl` is for.

`From` is a trait in the standard library with one method, `from`, which
builds a value of one type out of a value of another. `From<X>` names the
type it converts from, in the angle brackets. Here is the shape, on a
conversion between two temperature newtypes:

    struct Celsius(i32);
    struct Fahrenheit(i32);

    impl From<Celsius> for Fahrenheit {
        fn from(c: Celsius) -> Self {
            Fahrenheit(c.0 * 9 / 5 + 32)
        }
    }

Read the `impl` line as "`Fahrenheit` can be made from a `Celsius`". The body
takes the `Celsius` by value and builds the `Fahrenheit`. Once it exists, two
spellings call it, and they are the same call:

    let a = Fahrenheit::from(Celsius(100));      // Fahrenheit(212)
    let b: Fahrenheit = From::from(Celsius(0));  // Fahrenheit(32)

and there is a third, invisible one: `?`. Suppose a printer's error type,
`PrintError`, has a variant `Jam` that holds a paper-feed error, `JamError`,
and someone has written `impl From<JamError> for PrintError` (its body is
yours to work out, in section 5 step 4). Then this compiles:

    fn feed(sheets: u8) -> Result<u8, JamError> {
        if sheets == 0 { Err(JamError::Paper) } else { Ok(sheets) }
    }

    fn print_page(sheets: u8) -> Result<u8, PrintError> {
        let n = feed(sheets)?;
        Ok(n - 1)
    }

`print_page(3)` returns `Ok(2)`. `print_page(0)` returns
`Err(PrintError::Jam(JamError::Paper))`: `feed` failed, and the `?` called
that `from` to turn the `JamError` into a `PrintError` on the way out. Delete
the `impl` and the `?` line stops compiling. Section 5's experiment A records
exactly what the compiler says.

**A type converts from itself.** The standard library includes a `From` that
turns any type into itself by handing the value straight back. That is why
`?` works when the inner error type and the function's error type are the
same: `From::from` is still called, and it changes nothing. You never write
that one.

### E0277, four ways

E0277 is the compiler's general code for "this type does not have something
the code needs". Every `?` mistake in this unit produces it, so the first
line of the message is what tells them apart. Measured on rustc 1.93.1:

    error[E0277]: `?` couldn't convert the error to `SetError`
    error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result`
    error[E0277]: the `?` operator can only be used on `Option`s, not `Result`s, in a function that returns `Option`
    error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)

The first is "no `From` to relabel this error". The second is "this step can
fail by being empty, but the function can only report failures that are
errors": turn the `Option` into a `Result` first with U05's `ok_or`, then `?`
it. The third is the same mismatch the other way round: the step fails with
an error, and the function can only say "nothing". The fourth is "this
function has no way to report failure at all".
`FromResidual` is the name of the standard library machinery behind `?`; you
will never write it. Read it as "or something else built to accept `?`".

### New tools the exercise needs

**`()` and `Ok(())`.** `()`, said "unit", is the type with exactly one value,
also written `()`. It is what a function that returns nothing actually returns.
A function that does a job and can fail, but has nothing to hand back when it
succeeds, returns `Result<(), SomeError>`, and success is `Ok(())`.

**A test can return a `Result`.** A test function may be declared to return
`Result<(), SomeError>`, as long as the error type derives `Debug`. Then `?`
works inside it. The test passes if it returns `Ok(())`, and fails if it
returns an `Err`, printing the error.

**`.get(i)` and `.get_mut(i)` on a slice or `Vec`.** `v[i]` panics when `i` is
past the end. `v.get(i)` does not: it returns an `Option`, `Some` with a shared
reference to the element, or `None`. `v.get_mut(i)` is the same with an
exclusive reference, so you can write through it.

    let v = vec![10u16, 20, 30];
    v.get(1)      // Some(&20)
    v.get(3)      // None

    let mut w = vec![10u16, 20, 30];
    if let Some(slot) = w.get_mut(0) {
        *slot = 99;                     // w is now [99, 20, 30]
    }

`?` binds tighter than `*`, so `*v.get(1)?` means `*(v.get(1)?)`: the `?`
runs first and hands over the `&u16`, then the `*` copies the number out.

**Pairs.** `(usize, u16)` is a tuple type: a pair of values of those two types,
in that order. `(2, 35)` is a value of it. `p.0` is the first item and `p.1`
the second. A slice of pairs is `&[(usize, u16)]`, and a test can write one as
`&[(0, 5), (2, 35)]`. Looping over a slice of pairs gives a reference to each
pair, and `p.0` and `p.1` read straight through it:

    let pairs = [(0usize, 5u16), (2, 35)];
    for p in &pairs {
        println!("index {} value {}", p.0, p.1);   // index 0 value 5, then index 2 value 35
    }

**For reading only, not for the exercise.** Section 4 quotes two lines that
use these.

- `.ok()` turns a `Result` into an `Option`, throwing the error away:
  `Ok(7)` becomes `Some(7)` and any `Err` becomes `None`.
- `.map_err(...)` changes the error inside a `Result` and leaves an `Ok`
  alone. What goes in the brackets is a **closure**: a small function written
  inline, with its parameters between bars. `|_| SelectError::Empty` is a
  function that takes one argument, ignores it (that is the `_`), and returns
  `SelectError::Empty`. `|e| ...` would name the argument instead. Closures
  are covered properly later; this one shape is all section 4 uses.

## 4. Worked example

`~/projects/keyboard-cli`, read only. All of it is in
`crates/wh-config/src/store.rs`, which saves backups and key groups to disk,
except the last read.

### Four exits, two kinds of error

Near the end of `impl Store`, the function that saves the user's key groups:

    fn write_groups(&self, groups: &HashMap<String, Vec<u8>>) -> Result<(), StoreError> {

Skip the parameter, and skip the four lines that define `Cfg` (they borrow
data and use serde, which are later units). Then:

    fs::create_dir_all(&self.root)?;
    let text = serde_json::to_string_pretty(&Cfg { groups })?;
    let tmp_path = self
        .root
        .join(format!(".tmp-config-{}.json", std::process::id()));
    fs::write(&tmp_path, text)?;
    fs::rename(&tmp_path, self.config_path())?;
    Ok(())

Four `?`s, and they start from two different error types:

- `fs::create_dir_all`, `fs::write` and `fs::rename` each return a `Result`
  whose error is `std::io::Error`, the standard library's error for anything
  that goes through the operating system.
- `serde_json::to_string_pretty`, which turns a value into JSON text, returns a
  `Result` whose error is `serde_json::Error`.

The function returns `Result<(), StoreError>`, so every one of the four `?`s
calls `From::from` to turn its error into a `StoreError`. That only compiles
because two `From` implementations exist. Look at the top of the file, at
`pub enum StoreError`:

    Io(#[from] std::io::Error),

and a few lines below:

    Json(#[from] serde_json::Error),

`keyboard-cli` writes no `impl From` by hand anywhere. Every one of them is
written for it by an attribute: here, `#[from]` writes
`impl From<std::io::Error> for StoreError` (and the `Json` one) with the same
body shape as the `JamError` example in section 3. U08 shows the attribute that
writes this `From` impl for you. For now, read each `#[from]` line as "there is
a `From` for this, so `?` can relabel it".

The order matters too. The doc comment above the function says why: the JSON
goes into a temporary file, and only a `rename` puts it in place. If
`fs::write` fails, its `?` leaves the function and the `rename` line never
runs.

### An `Option` turned into a `Result`, then `?`

`Store::open`, near the top of `impl Store`:

    pub fn open() -> Result<Self, StoreError> {
        let dirs =
            directories::ProjectDirs::from("", "", "wh").ok_or(StoreError::NoHomeDirectory)?;
        Ok(Self::at(dirs.config_dir().to_path_buf()))
    }

`ProjectDirs::from` returns an `Option`: `None` when the user has no home
directory. The function returns a `Result`, so a bare `?` on the `Option`
would be the second E0277 from section 3. `ok_or` from U05 turns `None` into
`Err(StoreError::NoHomeDirectory)` first, and then `?` has a `Result` it can
work with. No conversion happens on that exit: the error is already a
`StoreError`, so the "converts from itself" `From` is the one called.

### `?` on an `Option`

`backup_sort_key`, just below `impl Store`, reads a backup's file name, which
is two numbers joined by a dot (seconds, then nanoseconds), as a pair of
numbers. In the middle of it:

    let (secs_str, nanos_str) = stem.split_once('.')?;
    let secs = secs_str.parse::<u64>().ok()?;
    let nanos = nanos_str.parse::<u32>().ok()?;
    Some((secs, nanos))

- `split_once('.')` returns `Some` with the text before and after the first
  `.`, or `None` if there is no `.`.
- `parse::<u64>()` reads text as a number. It returns a `Result`; `::<u64>`
  says which kind of number. `.ok()` (section 3) turns that into an `Option`.
- So all three `?`s are on an `Option`, and the last line is `Some(...)`.

These four lines sit inside `|stem| { ... }`, which is a closure: a small
function written inline (section 3). That closure returns an `Option`, so
these `?`s are allowed, and a `None` leaves the closure, not the whole of
`backup_sort_key`. Below it, `.unwrap_or((0, 0))` from U05 turns that `None`
into the pair `(0, 0)`. Ignore the `.and_then(...)` it is passed to.

### When `From` is not enough

Last, `crates/wh-proto/src/select.rs`, inside `Selector::parse`, the lines you
first met in U01:

    let usage = u8::from_str_radix(hex, 16)
        .map_err(|_| SelectError::BadHex(body.to_string()))?;

`u8::from_str_radix(hex, 16)` reads hexadecimal text as a `u8` and returns a
`Result` whose error is `std::num::ParseIntError`. `SelectError::BadHex` holds a
`String`, and `body.to_string()` makes an owned copy of the text the user
typed. Here the error is changed by hand, with `map_err`, before `?` sees it.
Section 6 asks why.

What makes these good examples: between them they show all three things `?`
does. `write_groups` relabels two foreign error types through `From`.
`Store::open` turns an `Option` into a `Result` and then exits.
`backup_sort_key` exits on `None`. And `Selector::parse` shows the one job
`From` cannot do.

## 5. Exercise

Requirements, each with examples of what it must do. The examples tell you
what to build, not how.

The domain is a keyboard's key depths: how far down each key has to travel
before it registers, in tenths of a millimetre. A depth from 1 (0.1 mm) to 40
(4.0 mm), inclusive, is valid. A board's depths are a slice of `u16`, one per
key, and a key is named by its index in that slice.

Start with `cargo new --lib units/u06-question-mark`, inheriting the edition
from the workspace.

1. **The inner error.** Define `DepthError`, with two variants, `TooShallow`
   and `TooDeep`, each carrying the offending depth as a `u16`. Derive `Debug`
   and `PartialEq` (U05), so tests can compare errors with `assert_eq!`.

2. **The outer error.** Define `SetError`, with two variants: `NoSuchKey`,
   carrying the index that was asked for as a `usize`, and `Depth`, carrying a
   whole `DepthError`. Derive the same two.

3. **`check_depth`.** A free function. It takes a depth as a `u16` and returns
   a `Result` whose success value is that same depth and whose error is a
   `DepthError`. No `?` in this one: it is where errors start.

   | Depth given | Returns |
   |---|---|
   | `1` | `Ok(1)` |
   | `25` | `Ok(25)` |
   | `40` | `Ok(40)` |
   | `0` | `Err(DepthError::TooShallow(0))` |
   | `41` | `Err(DepthError::TooDeep(41))` |
   | `400` | `Err(DepthError::TooDeep(400))` |

4. **The conversion.** Implement `From` so that a `SetError` can be made from a
   `DepthError`, by wrapping it in the `Depth` variant (section 3, "Traits, and
   writing `impl From<X> for Y`").

   | Call | Returns |
   |---|---|
   | `SetError::from(DepthError::TooDeep(41))` | `SetError::Depth(DepthError::TooDeep(41))` |
   | `SetError::from(DepthError::TooShallow(0))` | `SetError::Depth(DepthError::TooShallow(0))` |

5. **`set_depth`.** A free function. It takes the board's depths (and changes
   one of them in the caller's own slice), a key index, and a new depth. It
   returns `Ok(())` on success and a `SetError` on failure. Two rules:

   - Check the depth first, with `check_depth` and a `?`. That `?` is where
     your `From` gets called.
   - Then find the key's slot with `get_mut`, turn a missing slot into
     `SetError::NoSuchKey` with U05's `ok_or`, and `?` that too.

   On any error the slice is left exactly as it was.

   Every row starts from depths `10, 20, 30`:

   | Index | Depth | Returns | Depths after |
   |---|---|---|---|
   | 1 | 25 | `Ok(())` | 10, 25, 30 |
   | 2 | 40 | `Ok(())` | 10, 20, 40 |
   | 3 | 25 | `Err(SetError::NoSuchKey(3))` | 10, 20, 30 |
   | 1 | 0 | `Err(SetError::Depth(DepthError::TooShallow(0)))` | 10, 20, 30 |
   | 7 | 99 | `Err(SetError::Depth(DepthError::TooDeep(99)))` | 10, 20, 30 |

   The last row has two things wrong with it. The depth is reported, because
   the depth is checked first.

   And on an empty slice, index 0 with depth 5 gives
   `Err(SetError::NoSuchKey(0))`, with no panic.

6. **`set_many`.** A free function. It takes the board's depths and a slice of
   changes, each change being a pair of a key index (`usize`) and a new depth
   (`u16`) (section 3, "Pairs"). It applies the changes in order with
   `set_depth`, using `?`, and returns `Ok(())` if all of them worked. At the
   first change that fails it returns that change's error, and does not try
   any change after it. Changes made before the failure stay made.

   Every row starts from depths `10, 20, 30`:

   | Changes | Returns | Depths after |
   |---|---|---|
   | `(0, 5)`, `(2, 35)` | `Ok(())` | 5, 20, 35 |
   | none (an empty slice) | `Ok(())` | 10, 20, 30 |
   | `(0, 5)`, `(1, 0)`, `(2, 35)` | `Err(SetError::Depth(DepthError::TooShallow(0)))` | 5, 20, 30 |
   | `(0, 5)`, `(9, 12)` | `Err(SetError::NoSuchKey(9))` | 5, 20, 30 |

   Pass the depths straight on to `set_depth` as you received them. You
   already hold a `&mut [u16]`, so do not add another `&mut` in front.
   Handing a `&mut` you hold to another function lends it for the length of
   that call, and it comes back to you afterwards, so the next turn of the
   loop can hand it on again.

   In row three, key 0 was changed before the failure and stays at 5. Key 2
   is still 30, because `(2, 35)` was never tried. The `?` in `set_depth`
   returns a `SetError` and `set_many` returns a `SetError` too, so the `?` in
   `set_many` relabels nothing: it is the "converts from itself" `From` from
   section 3.

7. **`deeper`.** A free function. It takes the board's depths (only reading
   them) and two key indexes, and returns an `Option<u16>`: the larger of the
   two keys' depths, or `None` if either index is past the end. Look up each
   key with `get` and a `?`, so there is no `match` and no `if let` on the
   lookups.

   Every row uses depths `10, 25, 30`:

   | First index | Second index | Returns |
   |---|---|---|
   | 0 | 2 | `Some(30)` |
   | 2 | 0 | `Some(30)` |
   | 1 | 1 | `Some(25)` |
   | 0 | 3 | `None` |
   | 5 | 0 | `None` |

   And on an empty slice, indexes 0 and 0 give `None`.

8. **Tests.** At least one test per row below.

   | Test | Asserts |
   |---|---|
   | check depth | all six rows of the table under step 3 |
   | from wraps | both rows of the table under step 4 |
   | set ok | rows one and two under step 5: the result and the depths after |
   | set no such key | row three under step 5: the error, and depths still 10, 20, 30 |
   | set bad depth | row four under step 5: the error, and depths still 10, 20, 30 |
   | set checks depth first | row five under step 5 |
   | set many | all four rows under step 6, each with its depths after |
   | deeper | all five rows under step 7, plus the empty slice |
   | question mark in a test | declared to return `Result<(), SetError>`; on depths 10, 20, 30 it calls `set_depth` for index 0 and depth 35 with a `?` on the end (no `assert_eq!` on the result), then asserts the depths are 35, 20, 30, and ends with `Ok(())` |

   **Why "from wraps" exists.** In the rest of the crate your `From` is only
   ever called invisibly, by a `?`. This test calls it by name. If it passes,
   you have seen with your own eyes that the conversion behind `?` is an
   ordinary function you wrote, with an ordinary result you can compare.

   **Why "question mark in a test" exists.** Its assertion is easy. Its job is
   to show that `?` works in any function whose return type can carry the
   error, a test included (section 3, "A test can return a `Result`"). If the
   `set_depth` call ever failed, the `?` would return the error, and the test
   would fail and print it. Experiment B shows both what happens without the
   return type and what that printed failure looks like.

9. **Four experiments.** For each, make the change, read the whole output, and
   record what it asks for in `docs/critiques/u06.md`. Then undo the change.

   **Experiment A**, no conversion:
   1. Comment out your whole `impl From` block.
   2. Run `cargo build`, not `cargo test`. `cargo build` compiles only your
      library. `cargo test` also compiles your "from wraps" test, which calls
      `SetError::from` by name, and that adds two more errors (E0308) that
      would bury the one this experiment is about.
   3. Record: the error code, the first line of the message exactly, and which
      line and character the `^` points at.
   4. Record the line that starts `= note: the question mark operation`. It is
      the compiler saying, in its own words, that `?` calls `From`.
   5. A `note:` also says `DepthError` could instead implement `Into<SetError>`.
      `Into` is the same conversion seen from the other side, and writing
      `From` gives you `Into` for free. Ignore it.
   6. Restore the block.

   **Experiment B**, nowhere to send the error:
   1. Add a new test that does not declare a return type, containing
      `let d = check_depth(5)?;` and then an `assert_eq!` that `d` is `5`.
   2. Run `cargo test`. Record the error code, the first line of the message
      exactly, and the label under the function's own name.
   3. The `help:` suggests `Result<(), Box<dyn std::error::Error>>`. Do not take
      it. `Box<dyn ...>` is U18, and it would not compile here anyway, because
      your enums are not yet the standard library's kind of error type (U07).
   4. Instead give the test the return type `Result<(), DepthError>` and end it
      with `Ok(())`. Run `cargo test` and record that it passes.
   5. Change `check_depth(5)` to `check_depth(0)`, leaving the `assert_eq!`
      alone. Run `cargo test` and record the line the failing
      test prints under its `stdout` heading. It should be
      `Error: TooShallow(0)`.
   6. Delete the test.

   **Experiment C**, an `Option` where a `Result` was expected:
   1. In `set_depth`, delete the `ok_or(...)` call, leaving the `?` straight on
      the result of `get_mut`.
   2. Run `cargo test`. Record the error code, the first line of the message
      exactly, and the advice after the `^`.
   3. Compare that advice with the line you deleted. Record whether it is the
      same fix.
   4. Restore the line.

   **Experiment D**, writing a `?` out by hand:
   1. In `set_depth`, replace the `?` on the depth check with the full `match`
      from "What `?` stands for" in section 3, including the
      `return Err(From::from(e))` arm.
   2. Run `cargo test` and `cargo clippy --all-targets`. Record that every test
      still passes and that clippy is quiet.
   3. Change the arm to `return Err(e)`, with no `From::from`.
   4. Run `cargo test`. Record the error code, the "expected ..., found ..."
      text exactly, and the suggestion in the `help:` line that starts "try
      wrapping the expression in". (There are two `help:` lines; that is the
      second.) Compare the suggestion with the body of your `From`.
   5. Put the `?` back.

10. **Clean.** `cargo test`, `cargo clippy --all-targets` and
    `cargo fmt --check` all pass at the root.

## 6. Compare and critique

Put your `set_depth` and `set_many` next to `write_groups` and `Store::open`
in `keyboard-cli/crates/wh-config/src/store.rs`, and keep `Selector::parse` in
`crates/wh-proto/src/select.rs` open too. Answer in `docs/critiques/u06.md`:

1. For each of the four `?`s in `write_groups`, name the error type it starts
   from, and the type its `From::from` call turns it into. Then do the same
   for each `?` in your `set_depth`, `set_many` and `deeper`. Which of your
   `?`s call the `From` you wrote, which call the "converts from itself"
   `From`, and which have no error to convert at all?
2. `Store::open` writes `.ok_or(StoreError::NoHomeDirectory)?`, and your
   `set_depth` turns a missing slot into an error the same way. Using what you
   recorded in experiment C, say what would happen if `Store::open` dropped the
   `ok_or` and wrote `?` straight after `ProjectDirs::from(...)`.
3. `Selector::parse` uses `map_err` instead of a `From`. Suppose someone wrote
   `impl From<std::num::ParseIntError> for SelectError` and deleted the
   `map_err` call. The body of that `from` receives one thing, the
   `ParseIntError`. Could it build `SelectError::BadHex(body.to_string())`?
   What does `BadHex` need that a `From` never gets to see?
4. In `write_groups`, suppose `fs::write` fails. Which of the lines after it
   run, and what state is the real config file in afterwards? Now your
   `set_many` with the changes `(0, 5)`, `(1, 0)`, `(2, 35)` on depths
   10, 20, 30: what are the depths afterwards? Which of the two leaves a
   half-finished job behind when a `?` exits early, and how could you
   rearrange `set_many` so that it changes nothing unless every change is
   valid?

## 7. Self-check

Answer without looking. Each question is about the snippet above it.

1. Given:

       fn pick(v: &[u8]) -> Option<u8> {
           let a = *v.get(0)?;                          // line 2
           let b = *v.get(1)?;                          // line 3
           if a % 2 == 0 { Some(a) } else { Some(b) }   // line 4
       }

   What does each call return, and on which line does the function return?
   (a) `pick(&[3, 8])`
   (b) `pick(&[4, 7])`
   (c) `pick(&[4])`
   (d) `pick(&[])`

2. Given:

       enum ReadError { Empty }
       enum AppError { Read(ReadError) }
       fn read(n: u8) -> Result<u8, ReadError> {
           if n == 0 { Err(ReadError::Empty) } else { Ok(n) }
       }
       fn run(n: u8) -> Result<u8, AppError> {
           let x = read(n)?;
           Ok(x + 1)
       }

   (a) Which line does the compiler reject, and with which error code?
   (b) Write the first line (the `impl ... for ...` line) of the item that
   fixes it.
   (c) With that item added, wrapping the error in `AppError::Read`, what do
   `run(0)` and `run(4)` return?

3. Given:

       #[derive(Debug)]
       enum PortError { Missing }

       fn port(v: &[u16]) -> Result<u16, PortError> {
           let p = *v.get(0)?;
           Ok(p)
       }

   (a) Which error code, and which of the four first lines from section 3's
   "E0277, four ways"?
   (b) Rewrite the `let p` line so the function compiles.
   (c) After your fix, what does `port(&[])` return?

4. Using your own `check_depth`, `DepthError` and `SetError`:

       fn log_depth(raw: u16) {
           let d = check_depth(raw)?;   // line 2
           println!("{d}");
       }

   (a) Which error code?
   (b) For each return type below, with `Ok(())` (or, for the `Option`,
   `Some(())`) added as the last line, say whether line 2 then compiles:
   `Result<(), DepthError>`, `Result<(), SetError>`, `Option<()>`.

5. Using your own `check_depth`, `DepthError` and `SetError`:

       fn a(n: u16) -> Result<u16, SetError> {
           let d = check_depth(n)?;   // line 2
           Ok(d)
       }
       fn b(n: u16) -> Result<u16, SetError> {
           let d = a(n)?;             // line 6
           Ok(d * 2)
       }

   (a) What do `b(20)` and `b(50)` return?
   (b) On the error path, the `?` on line 2 and the `?` on line 6 each call a
   `From::from`. For each, name the type it converts from and the type it
   converts to, and say who wrote that `From`.
