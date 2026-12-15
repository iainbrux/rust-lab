# U07 Error enums with thiserror

<!-- pointers: SelectError, Empty, Unknown, AmbiguousWithGroup, NotOnDevice, suggestions, errors_are_helpful, named_key_absent_from_universe_errors, ValueError, OutOfRange, from_mm -->

Phase 2. An error enum lists every way one operation can fail, one variant
each, and each variant carries the data that describes its failure. The
`thiserror` crate writes the human-readable message for every variant from a
single line of text you put above it. The result is one value that does two
jobs: code can `match` on its variant and fields, and a person can read its
message.

## 1. Prerequisites

- U05, for `Result`, `Err`, and an error enum you wrote and compared by hand
  with `#[derive(Debug, PartialEq)]`.
- U06, for what a trait is ("a named set of methods that a type promises to
  have"). This
  unit leans on two standard ones, `Display` and `Error`.
- U01, which showed `ValueError`'s `#[derive(Debug, thiserror::Error,
  PartialEq)]` and its `#[error("...")]` line and said that `#[error]` is
  thiserror generating `Display`. This unit is where you write one.

## 2. What trips people up

- **The message is not the error.** The error is the variant plus its data:
  `OutOfRange` holding 140, 0 and 100. The message, "brightness 140 is out of
  range: use 0 to 100", is one way of showing that value to a person. Code
  should look at the variant and fields, never pick the message apart.
- **`{}` and `{:?}` print different things.** `{}` uses `Display`, which for
  your error is the `#[error]` text. `{:?}` uses `Debug`, which `derive`
  writes for you and which prints the variant's name and fields:
  `Unknown("glow")`. A test that compares against the wrong one fails with two
  strings that look nothing alike.
- **Every variant needs its own `#[error]`.** There is no default message.
  Leave one out and thiserror refuses to build the enum (experiment A).
- **The message text is checked when you compile.** A placeholder that names
  a field the variant does not have is a build error, not a blank in the
  output (experiment B). Tuple fields are numbered from 0, so a one-field
  variant has a `{0}` and no `{1}`.
- **thiserror is a separate crate, and it has two major versions.** It is not
  part of Rust. You add it as a dependency, and a plain `cargo add thiserror`
  picks the newest major version, 2. This unit uses 1, to match
  `keyboard-cli` and the error messages quoted below.

## 3. Concept

The Rust Programming Language, the "Using Structs to Structure Related Data"
chapter, section "An Example Program Using Structs", the part on printing a
struct. It is where `Display` and `Debug` are introduced, and why `{:?}` needs
a `derive` while `{}` needs more. Then the "Error Handling" chapter's section
"Recoverable Errors with `Result`", as background only: you met `Result` in
U05.

thiserror is not in the Book. Its own documentation is the front page at
`https://docs.rs/thiserror/1.0.69/thiserror/`. Read down to the end of the
list of `#[error(...)]` forms, and stop before `#[from]` and `#[source]`,
which are U08.

What to watch for:

- `#[derive(thiserror::Error)]` writes two things: the `Display` text (from
  your `#[error]` lines) and the standard library's `Error` trait. It does not
  write `Debug`. You derive that yourself, as `keyboard-cli` does.
- `thiserror::Error` is a path: the crate `thiserror`, then the item called
  `Error` inside it. Writing the full path in the `derive` means you need no
  `use` line, which is what both worked examples do.
- A mistake can be caught in two places: by thiserror itself, or by the
  compiler once thiserror has written its code. You cannot tell which from
  the `error[E....]` code alone. thiserror's errors never have one, but
  neither do some of the compiler's, in particular its checks on the text
  inside a format string (the same checks `format!` gets). What gives
  thiserror away is that its messages talk about its own attributes, such as
  a missing `#[error(...)]`. Experiments A and B show both kinds.

### New tools the exercise needs

Most of these are new. `&str`, `format!` and `.to_string()` on a `&str` came
up in U05 and U06, and are repeated here because this unit leans on them.
Each is small, and the exercise cannot be done without it.

**Adding a dependency.** A crate from crates.io is added to one unit, not to
the whole workspace. From the root:

    cargo add -p u07-thiserror thiserror@1

`-p u07-thiserror` says which unit (from the root, cargo cannot guess, because
the workspace has several). `@1` says major version 1. Cargo writes one line
under `[dependencies]` in `units/u07-thiserror/Cargo.toml`:

    thiserror = "1"

and prints, among other lines, `Adding thiserror v1.0.69 (available:
v2...)`, which is cargo telling you a newer major version exists and you did
not take it. The exact version chosen, 1.0.69, is recorded in `Cargo.lock` at
the root. There is one `Cargo.lock` for the whole workspace, shared by every
unit, and it also gains five crates that thiserror itself is built with.
Commit it with your unit.

**`Display`, `to_string()` and `format!`.** `Display` is the standard trait
for "show this to a person". `{}` in `println!` or `format!` calls it.
`Debug` is "show this to a programmer", and `{:?}` calls it. Any type with
`Display` also has `.to_string()`, which returns a new `String` holding
exactly what `{}` would print. These three give the same text:

    let a = err.to_string();
    let b = format!("{err}");
    let c = format!("{}", err);

You never write `Display` by hand in this unit. The `#[error]` line is the
`Display`.

**`Error` needs both.** The standard `Error` trait is declared as
`pub trait Error: Debug + Display`. Read the part after the colon as "only
types that already have `Debug` and `Display` may have this". thiserror
provides `Display`; `Debug` is yours to derive. Experiment C shows the error
you get if you forget.

**What goes inside `#[error("...")]`.** The text is the message, with
placeholders in braces filled from the variant's own fields.

| Variant shape | Placeholder | Example |
|---|---|---|
| unit, no fields | none, plain text | `#[error("not a finite number")]` |
| tuple, fields by position | `{0}`, `{1}`, ... counting from 0 | `#[error("bad hex value '{0}'")]` |
| struct, named fields | `{field_name}` | `#[error("{level} is above {limit}")]` on a variant with fields `level` and `limit` |

The same placeholder may appear more than once, and a field need not appear
at all. The quote marks around `'{0}'` in the second row are ordinary text:
they are printed as they are.

**Text you only read: `&str`.** A string literal like `"glow"` has the type
`&str`: an address and a length pointing at text stored somewhere else, the
text version of U04's slice. A function that only reads some text takes a
`&str`, and you can pass it a literal. You can compare one with `==`, ask
`.is_empty()`, and `match` on it with literal arms:

    match name {
        "red" => 1,
        "green" => 2,
        _ => 0,
    }

U11 and U12 cover `&str` properly.

**Making an owned `String` from it.** An error has to keep the text it
reports after the caller's text is gone, so its fields are owned `String`s
(U02), not `&str`. (A field that borrowed would need lifetimes, which are
U10.) `.to_string()` on a `&str` makes an owned copy:
`"glow".to_string()` is a `String` holding `glow`, and so is
`String::from("glow")`. You will write this in your function and in nearly
every test.

**Field name shorthand.** When you build a struct variant and a variable has
the same name as the field, `value: value` can be written `value`. Clippy
warns about the long form (`redundant_field_names`), so use the short one.

**`unwrap_err()`.** `unwrap` the other way round: on an `Err` it gives you the
error, and on an `Ok` it panics. In a test it is the quickest way to get the
error out so you can call `.to_string()` on it.

**`assert!` and `matches!`.** `assert!(x)` fails the test unless `x` is
`true`. `matches!(value, Pattern)` is `true` if the value fits the pattern,
the same patterns as a `match` arm. `_` stands for a field you do not care
about, and `{ .. }` for all the named fields of a struct variant:

    assert!(matches!(err, SettingError::Unknown(_)));
    assert!(matches!(err, SettingError::OutOfRange { .. }));

`matches!` checks the shape and does not use `==`, so it works on an enum
without `PartialEq`. `assert_eq!` does use `==` and needs it. One more
convenience: `assert_eq!` can compare a `String` with a literal directly, so
`assert_eq!(err.to_string(), "some text")` works.

## 4. Worked example

`~/projects/keyboard-cli`, read only.

### `SelectError`

`crates/wh-proto/src/select.rs`, the top of the file:

    #[derive(Debug, thiserror::Error, PartialEq)]
    pub enum SelectError {
        #[error("empty item in selector (double comma?)")]
        Empty,
        #[error("descending range '{0}'")]
        Descending(String),
        #[error("bad range end '{0}'")]
        BadRange(String),
        #[error("unknown key or group '{0}'{1}")]
        Unknown(String, String),
        #[error("'{0}' is not a key on this device")]
        NotOnDevice(String),
        #[error("bad hex value '{0}'")]
        BadHex(String),
        /// `wh keys ungroup` and `wh keys rename` both take a group's name directly rather than
        /// through this grammar, so either one resolves an ambiguous stored group without needing
        /// this name to work as a selector at all.
        #[error(
            "'{0}' is ambiguous as a selector (both a key or builtin group name and a stored group); \
             run `wh keys ungroup {0}` to remove it, or `wh keys rename {0} <new-name>` to give it an \
             unambiguous name"
        )]
        AmbiguousWithGroup(String),
    }

Every message is written for someone who has just mistyped a `--keys` flag,
and reads as a sentence about what they typed.

- **`Empty`** is a unit variant, but its message still guesses the cause:
  "(double comma?)". That guess is the user's next step.
- **`Unknown(String, String)`** carries the bad name and a second string: a
  hint. Further down the same file, inside `resolve`, the hint is built just
  before the error:

      let hint = match suggestions(n).first() {
          Some(s) => format!(" (did you mean '{s}'?)"),
          None => String::new(),
      };
      return Err(SelectError::Unknown(n.clone(), hint));

  `suggestions(n).first()` is an `Option` holding the closest known key name,
  if there is one. `String::new()` is an empty `String`. The message
  `'{0}'{1}` puts the hint straight after the quoted name, so it is either
  there in full or not there at all. Built by hand, the two cases print:

  | Value | `to_string()` |
  |---|---|
  | `Unknown("shft".to_string(), " (did you mean 'lshift'?)".to_string())` | `unknown key or group 'shft' (did you mean 'lshift'?)` |
  | `Unknown("qwerty".to_string(), String::new())` | `unknown key or group 'qwerty'` |

- **`AmbiguousWithGroup`** spends three source lines on one message. A `\`
  at the very end of a line inside a string joins the next line on, dropping
  the line break and the next line's leading spaces, so this prints as one
  line. It uses `{0}` three times, and names the two commands that would fix
  the problem. For `AmbiguousWithGroup("rt".to_string())`:

      'rt' is ambiguous as a selector (both a key or builtin group name and a stored group); run `wh keys ungroup rt` to remove it, or `wh keys rename rt <new-name>` to give it an unambiguous name

  The doc comment above it explains to the next programmer why those two
  commands are the right advice.

The data stays structured, so code does not have to read the message. In the
tests at the bottom of the same file, `named_key_absent_from_universe_errors`
checks both sides:

    assert_eq!(err, SelectError::NotOnDevice("b".to_string()));
    assert!(err.to_string().contains("b"));

The first line compares the value, variant and field. The second checks that
the text mentions the key. (`.contains` is true if its argument appears
anywhere in the string.)

### `ValueError`

`crates/wh-proto/src/value.rs`, the top of the file:

    #[derive(Debug, thiserror::Error, PartialEq)]
    pub enum ValueError {
        #[error("{0}mm is out of range ({1}mm to {2}mm)")]
        OutOfRange(f64, f64, f64),
        #[error("not a finite number")]
        NotFinite,
    }

and inside `Um::from_mm`, just below:

    return Err(ValueError::OutOfRange(mm, min_mm, max_mm));

`OutOfRange` carries the value and both bounds, so the message can state all
three. "Out of range" alone would leave the user guessing what the range was.

One detail of `{}` on an `f64`: it prints the shortest form that means the
same number, so `4.0` prints as `4` and `0.0` as `0`. (`{:?}` would print
`4.0`.)

| Value | `to_string()` |
|---|---|
| `ValueError::OutOfRange(4.01, 0.0, 4.0)` | `4.01mm is out of range (0mm to 4mm)` |
| `ValueError::NotFinite` | `not a finite number` |

What makes both enums good: every message tells the user what went wrong in
terms of what they typed, and most say what to do next. Meanwhile the
variants and fields are still there for code to `match` on, so nothing has to
search the text to find out what kind of failure it was.

## 5. Exercise

Requirements, each with examples of what it must do. The examples tell you
what to build, not how.

Start with `cargo new --lib units/u07-thiserror`, inheriting the edition from
the workspace. Then add thiserror 1 from the root, as in "Adding a
dependency" in section 3, and check the unit's `Cargo.toml` now has
`thiserror = "1"` under `[dependencies]`.

1. **The enum.** Define `SettingError`, deriving `Debug`, `PartialEq` and
   `thiserror::Error`, with exactly these three variants:

   | Variant | Shape | Carries |
   |---|---|---|
   | `EmptyName` | unit | nothing |
   | `Unknown` | tuple | one `String`: the name that was given |
   | `OutOfRange` | struct | `name: String`, `value: u32`, `min: u32`, `max: u32` |

2. **The messages.** Give each variant an `#[error]` so that `to_string()`
   returns exactly the text below. The text is everything between the
   backticks; the single quotes in the `Unknown` rows are part of it. Work out
   which parts of each message are fixed text and which are placeholders.

   | Value | `to_string()` |
   |---|---|
   | `SettingError::EmptyName` | `no setting name given (expected brightness or speed)` |
   | `SettingError::Unknown("glow".to_string())` | `unknown setting 'glow' (expected brightness or speed)` |
   | `SettingError::Unknown("Brightness".to_string())` | `unknown setting 'Brightness' (expected brightness or speed)` |
   | `OutOfRange` with name `"brightness"`, value 140, min 0, max 100 | `brightness 140 is out of range: use 0 to 100` |
   | `OutOfRange` with name `"speed"`, value 0, min 1, max 10 | `speed 0 is out of range: use 1 to 10` |

   And with `{:?}`, which you get from `derive(Debug)` without writing
   anything:

   | Expression | Result |
   |---|---|
   | `format!("{:?}", SettingError::Unknown("glow".to_string()))` | `Unknown("glow")` |
   | `format!("{:?}", ...)` on the speed `OutOfRange` above | `OutOfRange { name: "speed", value: 0, min: 1, max: 10 }` |

3. **`check_setting`.** A free function. It takes a setting's name, as text
   it only reads, and a value as a `u32`. There are two settings:

   | Setting | Lowest allowed | Highest allowed |
   |---|---|---|
   | `brightness` | 0 | 100 |
   | `speed` | 1 | 10 |

   Both ends are allowed. It returns `Ok` holding the value it was given when
   the name is known and the value is in range, and otherwise the matching
   error. Checks happen in this order: empty name, then unknown name, then
   range. So a bad name is reported even when the value is also bad.

   Brightness's lowest allowed value is 0, and a `u32` can never be below 0,
   so that end needs no check. Write `value < 0` anyway and the compiler
   warns that the comparison is useless, while clippy refuses it outright
   (`absurd_extreme_comparisons`, an error by default).

   In this table, the errors are written the way `{:?}` prints them. In a
   test, each `"..."` inside an error is built with `.to_string()`.

   | Call | Returns |
   |---|---|
   | `check_setting("brightness", 75)` | `Ok(75)` |
   | `check_setting("brightness", 0)` | `Ok(0)` |
   | `check_setting("brightness", 100)` | `Ok(100)` |
   | `check_setting("speed", 1)` | `Ok(1)` |
   | `check_setting("speed", 10)` | `Ok(10)` |
   | `check_setting("brightness", 140)` | `Err(OutOfRange { name: "brightness", value: 140, min: 0, max: 100 })` |
   | `check_setting("speed", 0)` | `Err(OutOfRange { name: "speed", value: 0, min: 1, max: 10 })` |
   | `check_setting("speed", 11)` | `Err(OutOfRange { name: "speed", value: 11, min: 1, max: 10 })` |
   | `check_setting("glow", 5)` | `Err(Unknown("glow"))` |
   | `check_setting("Brightness", 50)` | `Err(Unknown("Brightness"))`: names are exact, capitals matter |
   | `check_setting(" ", 50)` | `Err(Unknown(" "))`: a space is not an empty name |
   | `check_setting("", 5)` | `Err(EmptyName)` |
   | `check_setting("", 999)` | `Err(EmptyName)`: the name is checked first |
   | `check_setting("glow", 999)` | `Err(Unknown("glow"))` |

   Why hand back the value it was given: so a caller can write
   `let level = check_setting("brightness", input)?;` (U06) and only ever
   hold a value that has been checked.

4. **Tests.** One test per row below.

   | Test | Asserts |
   |---|---|
   | valid values | the five `Ok` rows from step 3, each with `assert_eq!` on the whole `Result` |
   | empty name, variant | `check_setting("", 5)` equals `Err(SettingError::EmptyName)` |
   | empty name, message | the error from `check_setting("", 5)`, through `.to_string()`, equals `no setting name given (expected brightness or speed)` |
   | unknown, variant | `check_setting("glow", 5)` equals `Err` of `Unknown` holding `"glow"`, and `check_setting("Brightness", 50)` equals `Err` of `Unknown` holding `"Brightness"` |
   | unknown, message | the error from `check_setting("glow", 5)` has the message `unknown setting 'glow' (expected brightness or speed)` |
   | out of range, variant | `check_setting("brightness", 140)` equals `Err` of the whole `OutOfRange` value, all four fields given |
   | out of range, message | the error from `check_setting("brightness", 140)` has the message `brightness 140 is out of range: use 0 to 100` |
   | speed zero, shape | the error from `check_setting("speed", 0)` passes `matches!(err, SettingError::OutOfRange { .. })`, and its message is `speed 0 is out of range: use 1 to 10` |
   | name before value | `check_setting("", 999)` equals `Err(SettingError::EmptyName)`, and `check_setting("glow", 999)` equals `Err` of `Unknown` holding `"glow"` |

   **Why the three "message" tests exist.** They look like they test
   thiserror rather than your code, and checking a library's output is
   normally redundant. They are here because the message is a promise to a
   person, and it is the one part the compiler cannot check for you. It
   checks that every placeholder names a real field. It cannot tell whether
   you named the right one: swap `{min}` and `{max}` and it compiles happily
   and prints "use 100 to 0". Only a test on the exact text catches that.
   Experiment D shows it. Each message test sits beside a variant test on
   purpose: the variant test pins down what code sees, the message test what
   a person sees, and either can break without the other.

   **Why "speed zero, shape" uses `matches!` instead.** Sometimes a caller
   cares which kind of failure it was and not the exact data inside. A shape
   test says exactly that much: it keeps passing if, say, the variant later
   gains another field. Write it this way here so you have used both.

5. **Four experiments.** For each one, make the change, build, and record in
   `docs/critiques/u07.md` the three things listed. Then undo the change and
   check the build is clean again.

   **Experiment A**, a variant with no message:
   1. Delete the `#[error(...)]` line above `Unknown`. Leave the others.
   2. Run `cargo build`.
   3. Record: the first line of the error, word for word; the source line
      its `-->` points at; and whether there is an `E` code after `error`.
      Section 3 says why there is or is not.

   **Experiment B**, a placeholder that names nothing:
   1. In `OutOfRange`'s message, change the `max` placeholder to `maximum`.
      Leave the field called `max`.
   2. Build. Record the error code, the exact name it says it cannot find,
      and what the `^^^^` underline sits under.
   3. Undo, then in `Unknown`'s message change `{0}` to `{1}`.
   4. Build. Record the first line of the error word for word, the `note:`
      line, and whether there is an `E` code. Then say who produced it,
      thiserror or the compiler, using the test in section 3 ("What to watch
      for"): does the message talk about a thiserror attribute, or about the
      format string? The first line's wording is confusing: in your notes,
      say in your own words what the real problem is.

   **Experiment C**, no `Debug`:
   1. Remove `Debug` from the `derive` list.
   2. Build. Record the error code, the trait the error says is missing, and
      the line under `note: required by a bound in` (it should match the
      declaration quoted in "`Error` needs both" in section 3).

   **Experiment D**, the swap the compiler cannot see:
   1. In `OutOfRange`'s message, swap the `{min}` and `{max}` placeholders.
   2. Build. Record whether it compiles.
   3. Run `cargo test`. Record which tests fail and which of your
      `OutOfRange` tests still pass, and the `left:` and `right:` lines of
      one failure.

6. **Clean.** `cargo test`, `cargo clippy --all-targets` and `cargo fmt
   --check` all pass at the root.

## 6. Compare and critique

Put your `SettingError` next to `SelectError` in
`keyboard-cli/crates/wh-proto/src/select.rs` and `ValueError` in
`keyboard-cli/crates/wh-proto/src/value.rs`. Answer in
`docs/critiques/u07.md`:

1. Their `Unknown(String, String)` carries a hint built when the error is
   made; your `Unknown` carries one `String`, and the list of valid names is
   fixed text in your `#[error]`. What can their message say that yours
   cannot? Your function knows two names and theirs knows over a hundred key
   names: which approach fits each, and why?
2. `ValueError::OutOfRange` is a tuple variant of three `f64`s, built in
   `from_mm` as `ValueError::OutOfRange(mm, min_mm, max_mm)`. Suppose someone
   had written `ValueError::OutOfRange(min_mm, mm, max_mm)`. Would it
   compile? Now the same kind of mistake in yours: the right values, put into
   the wrong fields on the line that builds the `OutOfRange`. Could that
   happen without the mistake being visible on that line? (Leave aside a
   wrong bound in your settings table; that is a different bug.) Which `#[error]` string, theirs
   or yours, is easier to check by eye?
3. `Empty` says "(double comma?)" and `AmbiguousWithGroup` names two commands.
   For each of your three variants, write down what its message tells the
   user to do next. Which says least? Rewrite that message, and list which of
   your tests the rewrite would break.
4. Their `errors_are_helpful` test checks messages with `.contains(...)`, for
   example that the empty-item message contains `"empty"`. Yours compare the
   exact text. Give one change to a message that their style would let
   through and yours would catch, and one harmless rewording that would break
   yours and not theirs. Which would you use in a project where the wording
   is still changing?

## 7. Self-check

Answer without looking. Each question is about the snippet above it.

1. Given:

       #[derive(Debug, thiserror::Error)]
       enum LedError {
           #[error("led {0} is not on this board")]
           Missing(u8),
       }
       let e = LedError::Missing(7);
       println!("{e}");     // line A
       println!("{e:?}");   // line B

   (a) What does line A print?
   (b) What does line B print?
   (c) Is `e.to_string() == "led 7 is not on this board"` true or false?

2. Given:

       #[derive(Debug, thiserror::Error)]
       enum LedError {
           #[error("brightness {level} is above {max}")]
           TooBright { level: u8, limit: u8 },
       }

   (a) Which error code does the build fail with, and which name does it say
   it cannot find?
   (b) The error's `help:` line suggests adding `use std::cmp::max;`, which
   would bring in a standard library function, `max`, that returns the larger
   of two numbers. Is that the fix? What has the compiler misunderstood?
   (c) Give the two edits that would each fix it properly.

3. Given:

       #[derive(Debug, thiserror::Error)]
       enum LedError {
           #[error("no leds")]
           NoLeds,
           Missing(u8),
           #[error("too many")]
           TooMany,
       }

   (a) Which line does the error point at?
   (b) Does the error have an `E` code? Who produced it, the compiler or
   thiserror?

4. Given the `ValueError` enum exactly as quoted in section 4, and:

       let e = ValueError::OutOfRange(4.5, 0.0, 4.0);
       let s = e.to_string();

   What is `s`, character for character?

5. Given:

       #[derive(Debug, thiserror::Error)]
       enum LedError {
           #[error("led {0} is not on this board")]
           Missing(u8),
       }
       let e = LedError::Missing(7);
       assert!(matches!(e, LedError::Missing(_)));   // line 7
       assert_eq!(e, LedError::Missing(7));          // line 8

   (a) One of lines 7 and 8 fails to compile. Which, with which error code
   (U05 met it on a `+`), and which trait does its `note:` say might be
   missing?
   (b) What one change to the `derive` line fixes it, and why does the other
   line not need it?
