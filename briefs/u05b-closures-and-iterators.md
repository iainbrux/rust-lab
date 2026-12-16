# U05b Closures and iterators

<!-- pointers: resolve, in_universe, retain, suggestions, levenshtein, list_backups, rename_group, GroupNotFound, label, name_for_usage, builtin_group, builtin_groups -->

Phase 2, added after U05. A closure is a small function written inline, with
its parameters between bars: `|n| n + 1`. Unlike an ordinary function, it can
use the variables around it, and Rust's borrowing rules from U04 apply to
everything it uses. Iterators are what most closures get handed to:
`.iter().filter(...).map(...).collect()` reads a list, keeps some of it,
changes each item, and builds a new list. Real error-handling code leans on
both (`.map_err(|e| ...)`, `.ok_or_else(|| ...)`), which is why this unit
sits before `?` in U06.

## 1. Prerequisites

U05, for `Option`, `Result`, `.unwrap_or`, `.ok_or`, `format!` and `&str`.
Finish its exercise first: section 6 here compares against your
`known_codes`. U04, for shared and exclusive borrows, "a borrow lasts until its
last use", slices and `*`. U02, for moves, `Copy` and E0382.

## 2. What trips people up

- **A closure borrows from the moment it is made, not the moment it is
  called.** `let mut bump = || count += 1;` takes the exclusive key to
  `count` on that line, and holds it until the last time `bump` is used.
  Reading `count` in between is the U04 error, E0502, even though nothing is
  "running". Experiment B shows it.
- **Iterators are lazy.** `names.iter().map(...)` on its own does nothing at
  all: it describes work, and something at the end has to pull the items
  through. `.collect()`, `.count()`, `.find(...)` or a `for` loop does the
  pulling. The compiler warns when nothing pulls, and its suggestion
  (`let _ = ...`) silences the warning without doing the work. Experiment A.
- **What arrives in the closure is often a reference, sometimes a reference to
  a reference.** `.filter` and `.find` only look at each item, so they hand the
  closure a `&` to it. On a `.iter()`, the item is already a `&`, so the
  closure gets a `&&`. Reading a field (`pair.0`) or calling a method
  (`n.len()`) sees through any number of `&`s. Comparing with `>` or `==`
  against a plain number does not: `|c| c > 0x2A` with `c` a `&u8` is E0308,
  and the help line suggests `*c`. The table in section 3 lists what each
  method hands over.
- **`.collect()` has to be told what to build.** It can build a `Vec`, a
  `String` and other things, and it takes its answer from the type it is
  assigned to or returned as. With no type anywhere it is E0282 or E0283,
  depending on how the result is used afterwards; both say "type annotations
  needed". With the wrong one, say building a `Vec<String>` from
  `&str` items, it is E0277, and the message labels the item type at every
  step of the chain, which is the quickest way to find where it went wrong.

## 3. Concept

The Rust Programming Language, the chapter "Functional Language Features:
Iterators and Closures":

- The closures section. Read it all except the last subsection, on moving
  captured values out of closures and the `Fn` traits: that is about writing
  functions that take closures as arguments, which waits for traits in U18.
  The `move` example in it uses a thread. Read it for what `move` does and
  ignore the thread, which is U23.
- The iterators section, "Processing a Series of Items with Iterators", all of
  it.
- Skip the rest of the chapter (the I/O project and the performance
  comparison).

What to watch for:

- A closure is a value. It can sit in a variable, be passed to a method, and
  be returned from a function. Every closure has its own type, which has no
  name you can write.
- The book's "three ways a closure captures" is the U04 split again: a
  shared borrow, an exclusive borrow, or taking ownership. Rust picks the
  weakest one that works, based on what the body does with each variable.

### New tools the exercise needs

**Writing a closure.** Parameters between bars, then the body. The parameter
types are usually worked out for you; you can write them when you want to.

    let add_one = |n: u32| n + 1;     // one parameter, type written out
    let add = |a, b| a + b;           // two parameters, types inferred
    let answer = || 42;               // no parameters
    let noisy = |n: u32| {            // a block body, several lines
        println!("got {n}");
        n * 2
    };

    add_one(4)      // 5
    add(2u32, 3)    // 5
    answer()        // 42

**The three ways it captures.** What the body does to a variable decides how
the closure holds it, and the U04 rules then apply for as long as the
closure is in use.

| Body does | Closure holds | While the closure is in use |
|---|---|---|
| reads `count` | a shared borrow of `count` | others may read `count`, nobody may change it |
| changes `count` (`count += 1`) | an exclusive borrow of `count` | nobody else may touch `count` (reading it is E0502), and the closure variable itself must be `let mut` (E0596) |
| has `move` in front: `move \|\| ...` | `count` itself, moved in | a `Copy` value is copied in and the original stays usable; anything else (a `String`, a `Vec`) is gone from the outside, E0382 |

The move happens once, when the closure is made. Calling the closure later
does not move anything again, so a `move` closure that only reads what it
holds can be called as many times as you like.

**Why `move` exists.** A closure that borrows a function's local variable
cannot outlive the function: the variable is gone when the function returns,
and the borrow would point at nothing. To hand a closure back to the caller,
it must own what it uses. Step 8 and experiment C show the error you get
otherwise.

**Returning a closure.** Since a closure's type has no name, a function that
returns one says what shape it has instead:

    fn adder(k: u32) -> impl Fn(u32) -> u32

Read the return type as "some closure that takes a `u32` and returns a
`u32`". Why it is written with `impl`, and what `Fn` is, are U18. This
return shape is all the exercise needs.

**A function name works where a closure is expected**, when the types match
exactly. With `code_of(name: &str) -> Option<u8>`:

    Some("tab").and_then(code_of)        // the same as .and_then(|n| code_of(n))

A method can be named the same way, through its type: `str::to_string` is
the `.to_string()` method used as a function, whose one argument is the
`&str` it would have been called on. So `.map(str::to_string)` is the same as
`.map(|s| s.to_string())`.

They must match exactly, though: each item of `names.iter()` over a `&[&str]`
is a `&&str`, not a `&str`, so `names.iter().filter_map(code_of)` is refused
with E0631, "type mismatch in function arguments". Write the closure there.

**`Option` and `Result` helpers that take a closure.** U05's shortcuts
opened the parcel. These change what is inside it, or decide what to do with
an empty one, and hand back another parcel.

| Call | On `Some(v)` or `Ok(v)` | On `None` or `Err(e)` |
|---|---|---|
| `.map(\|v\| ...)` | `Some` or `Ok` of what the closure returns | unchanged, closure not called |
| `.and_then(\|v\| ...)`, the closure returns an `Option` (or `Result`) | whatever the closure returns, which may be empty | unchanged, closure not called |
| `.filter(\|v\| ...)`, on an `Option` only; the closure gets `&v` and returns a `bool` | `Some(v)` if the closure says `true`, `None` if `false` | `None` |
| `.unwrap_or_else(\|\| ...)` | `v` | what the closure returns |
| `.ok_or_else(\|\| ...)`, on an `Option` only | `Ok(v)` | `Err` of what the closure returns |
| `.map_err(\|e\| ...)`, on a `Result` only | `Ok(v)`, unchanged | `Err` of what the closure returns |

`.map` versus `.and_then`: when the closure itself returns an `Option`,
`.map` wraps it again. `Some("tab").map(code_of)` is `Some(Some(0x2B))`, a
parcel in a parcel. `.and_then` does not wrap, so
`Some("tab").and_then(code_of)` is `Some(0x2B)`.

**Why `_else`.** `.unwrap_or(x)` and `.ok_or(x)` work out `x` before they
look in the parcel, every time. `.unwrap_or_else(|| x)` and
`.ok_or_else(|| x)` only call the closure when the parcel is empty. With a
cheap fixed value (`.unwrap_or(0)`) it makes no difference. With
`format!(...)`, which builds a new `String`, the first form builds it even
when it is thrown away. Use the `_else` form whenever building the fallback
does work. Self-check 4 shows the difference.

**Iterators.** `.iter()` on a slice or a `Vec` gives an iterator over
references to its items. These methods chain:

| Method | What it does | The closure gets | Ends the chain? |
|---|---|---|---|
| `.map(\|x\| ...)` | changes each item into what the closure returns | the item | no |
| `.filter(\|x\| ...)` | keeps the items where the closure returns `true` | a `&` to the item | no |
| `.filter_map(\|x\| ...)` | the closure returns an `Option`; keeps what is inside each `Some`, drops each `None` | the item | no |
| `.find(\|x\| ...)` | the first item where the closure returns `true`, as an `Option`; stops looking once it has one | a `&` to the item | yes |
| `.count()` | how many items there are | | yes |
| `.collect()` | builds a collection from the items | | yes |

What "the item" is depends on what came before. Straight after `.iter()` on
a slice of `T`, each item is a `&T`, so `.map` gets a `&T` and `.filter` gets
a `&&T`. After a `.map`, the items are whatever that map returned: if it
returned a `u8`, the next `.filter` gets a `&u8`. `.filter` and `.find` add a
`&` because they only look at the item and then pass it on unchanged.

`.collect()` builds what the receiving type says. Writing `Vec<_>` means "a
`Vec`, and work out what it holds":

    let lens: Vec<_> = ["esc", "space"].iter().map(|n| n.len()).collect();
    // lens is vec![3, 5]

In a function that returns `Vec<String>`, a final `.collect()` builds a
`Vec<String>` with no annotation needed.

**`.is_empty()`** on a `Vec` is `true` when it holds nothing. Use it to check
for an empty result in a test: `assert!(v.is_empty())`.
`assert_eq!(v, vec![])` works for a `Vec<u8>` but not for a `Vec<String>`,
where the compiler cannot tell what kind of empty `vec![]` is meant to be.

**`{:?}` on a `Vec` and on text.** A `Vec` prints in square brackets,
`[41, 43]`, with numbers in decimal as in U05. Text prints in double quotes
when it is inside something printed with `{:?}`: `Some("esc")`,
`Err("missing")`.

**Constants and pairs.** `const` names a fixed value, outside any function,
written in capitals. Its type must be written out:

    const LIMITS: &[(&str, u32)] = &[("short", 10), ("long", 50)];

`(&str, u32)` is a tuple type: a pair, a `&str` then a `u32`. `("short", 10)`
is a value of it. `p.0` is the first item and `p.1` the second, and they read
straight through references, so `p.0` works the same whether `p` is a pair,
a `&` to one or a `&&` to one. `LIMITS` is a slice of pairs, so
`LIMITS.iter()` gives a `&(&str, u32)` for each row.

**Hex in `format!`.** `{:02X}` prints a number in hexadecimal, upper case,
padded to at least two digits with zeros. `format!("0x{c:02X}")` with `c` as
`5u8` gives `"0x05"`, and with `0xE1` gives `"0xE1"`.

**`.to_string()`** on a `&str` makes an owned `String` copy of the text.

**Reading a number from text.** `text.parse::<u32>()` reads `text` as a
`u32`. The `::<u32>` says which kind of number to read. It returns a
`Result` whose error, printed with `{}`, says what was wrong:

| `text` | `text.parse::<u32>()` | the error printed with `{}` |
|---|---|---|
| `"300"` | `Ok(300)` | |
| `"abc"` | `Err(...)` | `invalid digit found in string` |
| `""` | `Err(...)` | `cannot parse integer from empty string` |
| `"-1"` | `Err(...)` | `invalid digit found in string` (a `u32` has no minus sign) |
| `"5000000000"` | `Err(...)` | `number too large to fit in target type` |

## 4. Worked example

`~/projects/keyboard-cli`, read only. Every file named below is safe to open
in full.

### A closure kept in a variable: `in_universe`

`crates/wh-proto/src/select.rs`, at the top of `resolve`. `universe` is a
parameter, a `&[u8]` holding the key codes this keyboard actually has:

    let in_universe = |u: &u8| universe.contains(u);

A closure stored under a name, with its parameter type written out. It
reads `universe`, so it holds a shared borrow of it. It is then used in five
places further down. Twice it is called like a function:

    if !in_universe(u) {

and three times it is handed to `.filter` by name, for example:

    g.into_iter().filter(in_universe).collect()

Handing a closure to `.filter` by name passes it by value, and by U02 that
should move it, so the second use would be E0382. It is not, because a
closure that holds only shared borrows is itself `Copy`: each `.filter` gets
a copy.

Naming it once means the "is this key on the board" rule is written once.

Further down, in the same function:

    out.retain(|u| !expanded.contains(u));

`Vec::retain` keeps only the items for which the closure returns `true`. This
line removes from `out` every key that is in `expanded`. The closure borrows
`expanded` while `retain` changes `out`, which is fine: they are different
variables, so the shared and exclusive borrows do not overlap.

### A full chain: `suggestions`

`crates/wh-proto/src/keys.rs`. When a name is not a key, `select.rs` asks this
for close spellings (U05 quoted the `hint` built from it):

    pub fn suggestions(input: &str) -> Vec<&'static str> {
        let n = input.to_ascii_lowercase();
        let mut scored: Vec<(usize, &'static str)> = TABLE
            .iter()
            .map(|&(k, _)| (levenshtein(&n, k), k))
            .filter(|&(d, _)| d <= 2)
            .collect();
        scored.sort();
        scored.into_iter().take(5).map(|(_, k)| k).collect()
    }

Ignore `&'static`, which is U12. `|&(k, _)|` takes the pair apart in the
parameter itself: read it as "call the first item `k` and ignore the second".
The `&` in that position is U09's subject; `|pair| ... pair.0 ...` does the
same job.

Read the chain in words:

1. Go through `TABLE`, the list of (name, code) pairs.
2. `.map`: turn each pair into a new pair, (how many edits away from `n` this
   name is, the name). `levenshtein` counts the edits.
3. `.filter`: keep the ones at most 2 edits away.
4. `.collect()` into the `Vec` that `scored` is declared as.
5. Sort, which puts the closest first.
6. Then a second chain: `.into_iter()` walks the `Vec` by value, `.take(5)`
   stops after five, `.map` keeps only the name, and `.collect()` builds the
   `Vec` the function returns, with no annotation because the return type
   says what to build.

The closure in step 2 uses `n`, a local variable, so it borrows it. That is
the capture from section 3, and it is why the work is a closure rather than a
separate function: a separate function would need `n` passed in.

### `.and_then` and `.ok_or_else` in the wild

`crates/wh-config/src/store.rs`, in `list_backups`:

    let looks_hidden_or_temp = path
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.starts_with('.'))
        .unwrap_or(true);

- `.file_name()` returns an `Option`: the last part of the path, or `None` if
  the path has no file name.
- That name is in the operating system's own format, which might not be valid
  text, so `.to_str()` also returns an `Option`. The closure returns an
  `Option`, so it goes in `.and_then`, not `.map`, or the result would be a
  parcel in a parcel.
- `.map` turns the text into a `bool`: does it start with a dot?
- `.unwrap_or(true)`: anything that failed on the way counts as hidden, and
  is skipped. A plain `true` costs nothing to build, so `_or` rather than
  `_or_else` is right here.

And in `rename_group`:

    let members = groups
        .remove(old)
        .ok_or_else(|| StoreError::GroupNotFound(old.to_string()))?;

`.remove(old)` takes a group out of a map and returns an `Option`: `None` if
there was no group by that name. `.ok_or_else` turns `None` into an error,
building the error only when it is needed, because `old.to_string()` makes a
new `String`. The `?` at the end is U06.

What makes these good examples: each closure is short, does one thing, and
uses something from the code around it. `in_universe` borrows `universe`,
`suggestions` borrows `n`, `rename_group` borrows `old`. That is what
closures are for.

## 5. Exercise

Requirements, each with example calls and the result they must give. The
examples tell you what to build, not how.

Start with `cargo new --lib units/u05b-closures`, inheriting the edition from
the workspace.

1. **`KEYS`.** A constant: a slice of (name, code) pairs, holding these four
   rows in this order. The same four keys as U05's `code_for`.

   | Name | Code |
   |---|---|
   | `"enter"` | `0x28` |
   | `"esc"` | `0x29` |
   | `"tab"` | `0x2B` |
   | `"space"` | `0x2C` |

2. **`code_of`.** A free function. It takes a key name and returns that key's
   code, or nothing. Same behaviour as U05's `code_for`, but no `match` on the
   name: look it up in `KEYS` with `.find`, then `.map`. Names are matched
   exactly as written.

   | Call | Returns |
   |---|---|
   | `code_of("esc")` | `Some(0x29)` |
   | `code_of("space")` | `Some(0x2C)` |
   | `code_of("ESC")` | `None` |
   | `code_of("")` | `None` |

3. **`label`.** A free function. It takes a code, a `u8`, and returns a
   `String`: the key's name if the code is in `KEYS`, and otherwise the code
   written as `0x` and two upper-case hex digits. No `match` and no `if`:
   `.find`, `.map`, then `.unwrap_or_else`.

   | Call | Returns |
   |---|---|
   | `label(0x29)` | `"esc"` |
   | `label(0x2C)` | `"space"` |
   | `label(0x50)` | `"0x50"` |
   | `label(0x05)` | `"0x05"` |
   | `label(0xE1)` | `"0xE1"` |

4. **`codes_for`.** A free function. Same requirement as U05's `known_codes`:
   it takes a slice of names and returns a `Vec<u8>` of the codes of the
   known ones, in order, skipping the unknown. This time no loop: one chain
   ending in `.collect()`, using `code_of`.

   | Call | Returns |
   |---|---|
   | `codes_for(&["esc", "nope", "tab"])` | `vec![0x29, 0x2B]` |
   | `codes_for(&["tab", "tab"])` | `vec![0x2B, 0x2B]` |
   | `codes_for(&["nope", "ESC"])` | an empty `Vec` |
   | `codes_for(&[])` | an empty `Vec` |

5. **`names_below`.** A free function. It takes a limit, a `u8`, and returns a
   `Vec<String>` holding the names of the keys whose code is less than the
   limit, in `KEYS` order. One chain. The closure that does the comparing
   uses `limit`, which is the capture from section 3.

   | Call | Returns |
   |---|---|
   | `names_below(0x2B)` | `vec!["enter", "esc"]` |
   | `names_below(0x29)` | `vec!["enter"]` |
   | `names_below(0x28)` | an empty `Vec` (0x28 is not less than 0x28) |
   | `names_below(0xFF)` | `vec!["enter", "esc", "tab", "space"]` |

6. **`require`.** A free function. It takes a name and returns either its
   code or a `String` saying what went wrong: a `Result` whose error type is
   `String`. Use `code_of` and `.ok_or_else`. (A `String` is a fine error for
   one exercise; U07 is about proper error types.)

   | Call | Returns |
   |---|---|
   | `require("esc")` | `Ok(0x29)` |
   | `require("nope")` | `Err` holding `no key named 'nope'` |
   | `require("")` | `Err` holding `no key named ''` |

7. **`parse_delay`.** A free function. It takes some text and returns either
   the delay it holds, a `u32`, or a `String` error. Use `.parse::<u32>()`
   and `.map_err`, and put the parse error's own message (section 3) in yours,
   after the text in quotes.

   | Call | Returns |
   |---|---|
   | `parse_delay("300")` | `Ok(300)` |
   | `parse_delay("0")` | `Ok(0)` |
   | `parse_delay("abc")` | `Err` holding `not a delay: 'abc' (invalid digit found in string)` |
   | `parse_delay("")` | `Err` holding `not a delay: '' (cannot parse integer from empty string)` |
   | `parse_delay("-1")` | `Err` holding `not a delay: '-1' (invalid digit found in string)` |

   The part in brackets is not text you type: it comes out of the error that
   `.map_err` hands the closure. That is the point of `|e|` rather than `|_|`.

8. **`longer_than`.** A free function. It takes a length, a `usize`, and
   returns a closure that takes a `&str` and returns `true` when that text is
   longer than the length ("Returning a closure", section 3).

   | Call | Returns |
   |---|---|
   | `longer_than(3)("space")` | `true` |
   | `longer_than(3)("enter")` | `true` |
   | `longer_than(3)("esc")` | `false` (3 is not longer than 3) |
   | `longer_than(0)("")` | `false` |
   | `longer_than(0)("a")` | `true` |

   `longer_than(3)("space")` calls `longer_than`, then calls the closure it
   returned. In a test you would more often store it first:
   `let f = longer_than(3);`, then `f("space")`.

   The body is one closure. Write it first with nothing in front of the bars.
   It will not compile: do experiment C before you fix it.

9. **Tests.** One test per row below.

   | Test | Asserts |
   |---|---|
   | code of | `code_of("esc")` is `Some(0x29)` and `code_of("ESC")` is `None` |
   | labels | `label(0x29)` is `"esc"`, `label(0x50)` is `"0x50"` and `label(0x05)` is `"0x05"` |
   | codes for | `codes_for(&["esc", "nope", "tab"])` is `vec![0x29, 0x2B]`, and `codes_for(&[])` is empty (`.is_empty()`, section 3) |
   | names below | `names_below(0x2B)` is `vec!["enter", "esc"]`, and `names_below(0x28)` is empty (`.is_empty()`, section 3) |
   | require | `require("esc")` is `Ok(0x29)`, and `require("nope")` is `Err(String::from("no key named 'nope'"))` |
   | parse delay | `parse_delay("300")` is `Ok(300)`, and the `"abc"` and `""` rows from step 7, each compared with `Err(String::from(...))` |
   | longer than | with `f` as `longer_than(3)`: `f("space")` is `true`, `f("esc")` is `false`; and `longer_than(0)("")` is `false` |

   `assert_eq!` can compare your `Vec<String>` with `vec!["enter", "esc"]`
   directly: a `String` and a `&str` compare by their text. `assert!(...)`
   checks a `bool` on its own, which suits `longer_than` (put a `!`
   in front for the `false` rows).

10. **Four experiments.** For each one, write the lines, read the whole
    message, and record what each step asks in `docs/critiques/u05b.md`. Then
    delete the lines (except in experiment C, which ends with the fix).

    **Experiment A**, nothing pulls:
    1. In a test, write `let names = ["esc", "tab"];` and then
       `names.iter().map(|n| { println!("looking at {n}"); n.len() });` with
       nothing after the `.map(...)`.
    2. Run `cargo test -- --nocapture` (so `println!` output from tests is
       shown). Record: whether it is an error or a warning, its first line,
       the `note:` line about iterators, and whether `looking at` was
       printed.
    3. Record what the `help:` line suggests, and why following it here would
       be wrong when it was right for `best_effort_eprintln` (U05,
       experiment C).
    4. Change the line to store the result:
       `let lens: Vec<usize> = ` in front, `.collect()` on the end, and add
       `assert_eq!(lens, vec![3, 3]);` after it. Run again and record what is
       printed.

    **Experiment B**, a closure that changes what it captured:
    1. In a test, write `let mut count = 0;`, then
       `let bump = || count += 1;` (no `mut` on `bump`), then `bump();` twice,
       then `assert_eq!(count, 2);`.
    2. Record: the error code, and what the message says calling `bump`
       requires.
    3. Add the `mut` it asks for. Then put `println!("so far {count}");`
       between the two `bump();` lines. Record: the error code, which line
       the message says the first borrow "occurs" on, and which line it says
       uses that borrow later.
    4. Move the `println!` to after the second `bump();`. Record whether it
       compiles, and why, using "a borrow lasts until its last use" from U04.

    **Experiment C**, a closure that outlives the function (step 8):
    1. With the body of `longer_than` written with nothing before the bars,
       run `cargo build`.
    2. Record: the error code, the variable the message says is borrowed, and
       what the `help:` line says to add.
    3. Record, in your own words, why the borrow cannot work: what happens to
       the length variable when `longer_than` returns?
    4. Apply the fix. This one stays in.

    **Experiment D**, `move` with a value that is not `Copy`:
    1. In a test, write `let name = String::from("space");`, then
       `let size = move || name.len();`, then `assert_eq!(size(), 5);`, then
       `println!("{name}");`.
    2. Record: the error code, and the line the message says `name` was moved
       on.
    3. Delete the word `move` and run again. Record whether it compiles, and
       which of the three captures in section 3 the closure uses now.
    4. In experiment C the variable moved in was a `usize`. Suppose
       `longer_than` printed its length on a line after the closure was
       made. Would that compile? Record why, using U02 and the `move` row of
       the table in section 3.

11. **Clean.** `cargo test`, `cargo clippy --all-targets` and `cargo fmt
    --check` all pass at the root.

If clippy says `filter(..).next()` should be `.find(..)`, it is right: they do
the same thing and `.find` says it directly.

## 6. Compare and critique

Put your code next to `crates/wh-proto/src/keys.rs` in `keyboard-cli`, the
functions `name_for_usage`, `label` and `builtin_group`, and the test
`builtin_groups`. Answer in `docs/critiques/u05b.md`:

1. Their `label` is split in two: `name_for_usage` returns an `Option`, and
   `label` adds the fallback. Yours does both in one function.
   (a) Their `.map(str::to_string)` passes a method by name (section 3).
   Write the closure it stands for. (`name_for_usage`'s `|&&(_, u)|` takes
   the pair apart in the parameter, like `|&(k, _)|` in section 4; the `&&`
   is U09's subject.)
   (b) `name_for_usage` is also called directly from two other crates,
   `wh-tui` and `wh-cli`. There is no need to open those callers (and
   `run.rs` in `wh-cli` stays shut, as U05 said). If
   `label` were the only function, what would a caller that wants "the name,
   or nothing" have to do with the `String` it got back?
2. `builtin_group` builds its list with `.map(|n| usage_for_name(n).unwrap())`.
   Your `codes_for` uses `.filter_map` and skips unknown names.
   (a) Suppose someone mistyped `"lshfit"` in the `"mods"` list. What happens
   when `builtin_group("mods")` is called? What would happen if it used a
   `.filter_map` like yours?
   (b) Which line of `builtin_groups` would catch each of the two outcomes,
   or would one of them slip through?
   (c) So which is right for a list written into the source code, and which
   for names a user typed, and why?
3. Put your U05 `known_codes` next to your `codes_for`. Same examples, same
   results. In each, point to the exact place where "skip the unknown names"
   happens. Which version would you rather read cold in three weeks, and is
   there anything the loop version can do more easily?
4. `in_universe` (section 4) captures `universe`. Which of the three ways
   from section 3 does it use, and what in its body tells you? Why would
   your `longer_than` fail without `move`, when `in_universe` is fine
   without it?

## 7. Self-check

Answer without looking. `code_of` and `KEYS` are yours from section 5.

1. Given:

       let names = ["esc", "tab", "nope"];
       let found: Vec<u8> = names
           .iter()
           .filter_map(|n| {
               println!("checking {n}");
               code_of(n)
           })
           .collect();
       println!("{found:?}");
       let first = names.iter().find(|n| {
           println!("looking at {n}");
           n.len() == 3
       });
       println!("{first:?}");

   What does it print, exactly, line by line? (`0x29` is 41 and `0x2B` is
   43.) Why is there only one `looking at` line?

2. Given:

       let mut total = 0u32;
       let mut add = |n: u32| total += n;   // line 2
       add(5);                              // line 3
       println!("{total}");                 // line 4
       add(7);                              // line 5

   (a) Which line does the compiler reject, and with which error code?
   (b) Which line does the message say the borrow of `total` occurs on: the
   line that made the closure or the line that first called it?
   (c) Delete line 5. Does it compile now, and what does it print?

3. Given:

       let name = String::from("space");    // line 1
       let size = move || name.len();       // line 2
       println!("{}", size());              // line 3
       println!("{}", size());              // line 4
       println!("{name}");                  // line 5

   (a) Which line is rejected, and with which error code?
   (b) Delete line 5. Do lines 3 and 4 both work, and why does the second
   call not need `name` moved again?
   (c) Put line 5 back and delete the word `move` instead. Does it compile,
   and what does it print?

4. Given:

       fn noisy() -> String {
           println!("built");
           String::from("missing")
       }

       let a = code_of("esc").ok_or(noisy());
       let b = code_of("esc").ok_or_else(|| noisy());
       let c = code_of("nope").ok_or_else(|| noisy());
       println!("{a:?} {b:?} {c:?}");

   (a) How many times is `built` printed, and by which of `a`, `b` and `c`?
   (b) What does the last line print?

5. Given:

       let p = code_of("esc").map(|c| c + 1);
       let q = code_of("nope").map(|c| c + 1);
       let r = code_of("tab").filter(|c| *c > 0x2B);
       let s = code_of("space").filter(|c| *c > 0x2B);
       println!("{p:?} {q:?} {r:?} {s:?}");
       let t = Some("tab").and_then(code_of);
       let u = Some("nope").and_then(code_of);
       let v = Some("tab").map(code_of);
       println!("{t:?} {u:?} {v:?}");

   (a) What do the two `println!` lines print? (`0x29` is 41, `0x2B` is 43,
   `0x2C` is 44.)
   (b) Why does `r`'s closure need the `*`, and what error code would you get
   without it?
