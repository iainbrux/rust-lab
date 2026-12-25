# Progress

One row per unit. `Status` is one of `not started`, `in progress` or `done`.

The `Note` column is the important one. Write down where you got stuck, what
surprised you, or what you still do not believe. Coming back cold in three
weeks, that is the only genuinely useful information on the page.

| Unit | Title | Status | Completed | Note |
|---|---|---|---|---|
| U00 | Sandbox and toolchain | done | 2026-12-08 | Manifest read and critique done on the other laptop, not pushed yet. A `members` glob that matches nothing is read as a literal path. `#[cfg(test)]` removes `mod tests` from the plain lib build, so a private fn only tests call is dead code there. Integer overflow panics in debug and wraps in release; pinned with `[profile.release] overflow-checks = true`, which only works in the root manifest. Plain `cargo clippy` skips tests: use `--all-targets`. |
| U01 | The syntax Go does not have | done | 2026-12-12 | Self-check passed with one hint and one correction. Forgot the never type: `unreachable!` has type `!`, which is why it fits any match arm. `#[derive(Debug)]` is the compiler's work; `#[error]` is thiserror's derive reading its own attribute to generate `Display`. In `select.rs`, `vec![]` inside an `if` is the block's value, not a `return`. Still shaky until U02/U09: `*u` on line 120 (u is `&u8` because the loop is over `&self.items`) versus plain `u` on line 145 (an owned `u8`). Closures (`\|u: &u8\|`) noted, not yet covered. |
| U02 | Ownership, moves and Copy | done | 2026-12-13 | First pass at the exercise used `&self` on `shout`, so the "use after shout" experiment showed a lint instead of E0382; consuming only shows up when the method takes `self`. Dead-code warnings again (fixed with `pub`, as in U00). Explained `Copy` by size and stack/heap at first ("only two-byte types"); the real rule is that copying the bytes must be the whole job, or two owners free one allocation. Critique: my `shout(self)` + `to_uppercase()` forces a clone for nothing; `&self` is better there. Drops happen at the end of the owner's scope, placed by the compiler; popping a stack frame does not free heap memory. Self-check questions reworked into snippet form after the abstract ones proved too vague. |
| U03 | Box and the heap | done | 2026-12-13 | Struggled with the recursion in `depth`: first a catch-all arm that called `depth` on `self` (never moves down the chain), then `index + 1` (`index` is a label, not a count). The count lives nowhere; each `Step` asks its `source` and adds 1. `size_of::<Fault>()` was 24, not the 16 I expected: the extra 8 is the enum tag (which variant it is), padded to 8-byte alignment. Tags were never taught before the question needed them, which is now a brief-writing rule in the spec. The experiment test was left in and broke the build; record the error, then delete the lines. Self-check 8 of 9: knew E0072's meaning but not the code, and 7.1(b)'s blank is `Fault`. |
| U04 | `&T` versus `&mut T` | done | 2026-12-16 | `clamp_all` first looped with `.iter()` and assigned `slice[i]`: E0506, the loop held addresses while I asked for the keys. Fix was to loop over the `&mut` slice itself and write `*num = max` (and I had been assigning the element to itself). A bare `[u16]` cannot be stored in a variable (no length); an array `[u16; 5]` can, passed as `&mut list`. `two_readers` first called `queued` on `inbox`, not through `r1`/`r2`, so it tested nothing. Experiment D first dropped the `&` entirely (E0277) instead of swapping `&mut` for `&`. A borrow ends at its last use, not at the end of the block. Self-check passed after corrections: guessed codes for 3(b) (E0596, not E0425) and 5(b) (E0308, not E0384) instead of reasoning from what was refused, and mixed up which half of the rule question 1 breaks ("never both"). Earlier briefs sent me into `session.rs` and `replay.rs`, which show parts of `frame.rs`; if any of it stuck, U10's design is not fully blind. |
| U05 | Option and Result | done | 2026-12-20 | Step 2 was vague about what "known" meant: it means `code_for` returns `Some`, there is no second list. `&[&str]` is the idiomatic way to take several names, not a smell. Experiment C first lacked a semicolon, so the call was the block's value (E0308). Changing `UnknownKey` to carry a `String` gave E0308 and E0277 until every constructor, pattern and test was updated. `as` truncates whole numbers (`300u32 as u8` is 44) and clamps floats (`100000.0 as u16` is 65535), which is why `from_mm` checks before casting with caller-chosen limits and my `Binding::new` with fixed limits 1 to 50 does not. `.is_err()` let a planted wrong variant through; exact `assert_eq!` against the variant caught it. Moved on with loose ends: section 6 notes 6.1 to 6.3 unrevised (a lookup has one way to fail, so `Err(NotFound)` says no more than `None`; the second `String` in `SelectError::Unknown` is the did-you-mean hint), experiment C's `best_effort_eprintln` comparison not written, `test_zero_is_err` not deleted, `cargo fmt` not run, section 7 self-check not done. |
| U05b | Closures and iterators | in progress | | |
| U06 | The `?` operator | not started | | |
| U07 | Error enums with thiserror | not started | | |
| U08 | Layering errors across crates | not started | | |
| U09 | `&` and `*` in expressions versus patterns | not started | | |
| U10 | Borrowing from an input buffer, and lifetimes | not started | | |
| U11 | Owned versus borrowed returns | not started | | |
| U12 | Static strings and borrowed structs | not started | | |
| U13 | Modules and visibility | not started | | |
| U14 | Workspaces and crate boundaries | not started | | |
| U15 | Tests, and what a good test is | not started | | |
| U16 | Newtypes and the invariant boundary | not started | | |
| U17 | Traits versus Go interfaces | not started | | |
| U18 | Generics versus dyn | not started | | |
| U19 | Traits as a testing seam | not started | | |
| U20 | Serde, derive macros and the orphan rule | not started | | |
| U21 | Shared ownership: Rc and Arc | not started | | |
| U22 | Interior mutability: Cell and RefCell | not started | | |
| U23 | Concurrency: threads, Send and Sync | not started | | |
| U24 | How a keyboard talks: USB, HID and reports | not started | | |
| U25 | The two things called a shim | not started | | |
| U26 | Capture and diff methodology | not started | | |
| U27 | State diffing, the other way to find out | not started | | |
| U28 | Golden testing against real traffic | not started | | |
| U29 | The write path: from a flag to bytes on the wire | not started | | |
| U30 | Does it survive a power cycle? | not started | | |
| U31 | Build a complete CLI | not started | | |
| U32 | Shipping it | not started | | |
| U33 | Critique the reference | not started | | |
