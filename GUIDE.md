# Rust Learning Guide

The map. Thirty-five units, U00 to U33 plus U05b, across nine phases. The
design, and the reasoning behind the ordering, lives in
`docs/superpowers/specs/2026-08-28-rust-learning-guide-design.md`. This file is
the index and the re-entry ritual.

## Re-entry ritual

Do these four things every time you come back, however long the gap:

1. Read `PROGRESS.md` and find the current unit. The note column matters more
   than the status column: what confused you is more useful than how far you got.
2. Run `cargo test` at this repo root to confirm every finished unit still
   passes. Before U00 is done this fails, and that is expected. The comment in
   `Cargo.toml` says why.
3. Run `scripts/check-pointers.sh` to catch reference drift in `keyboard-cli`.
   Not written yet. Until it is, spot-check the pointer line in the brief you
   are about to open.
4. Open the brief for the current unit and read its Prerequisites section first.

## How a brief works

Every brief in `briefs/` has the same seven sections: Prerequisites, What trips
people up (called "Coming from Go" in U00 to U02), Concept, Worked example,
Exercise, Compare and critique, Self-check. Each one
also carries a machine-readable pointer line near the top, of the form

    <!-- pointers: symbol-one, symbol-two -->

which is what `scripts/check-pointers.sh` will grep `keyboard-cli` for once it
exists. Add to it whenever a brief starts citing a new symbol.

## The rules, in one line each

Iain types every line of Rust in `units/`. `~/projects/keyboard-cli` is read
only and never gets a `cargo` run. Captures are read where they live and copied
nowhere. The full versions are in `CLAUDE.md`.

## Units

### Phase 0: Setup and reading

- **U00** Sandbox and toolchain  <-- brief written
- **U01** The syntax Go does not have  <-- brief written

### Phase 1: Ownership, moves and references

- **U02** Ownership, moves and Copy  <-- brief written
- **U03** Box and the heap  <-- brief written
- **U04** `&T` versus `&mut T`  <-- brief written

### Phase 2: Errors

- **U05** Option and Result  <-- brief written
- **U05b** Closures and iterators  <-- brief written
- **U06** The `?` operator  <-- brief written
- **U07** Error enums with thiserror  <-- brief written
- **U08** Layering errors across crates  <-- brief written

### Phase 3: Lifetimes and borrowed data

- **U09** `&` and `*` in expressions versus patterns
- **U10** Borrowing from an input buffer, and lifetimes
- **U11** Owned versus borrowed returns
- **U12** Static strings and borrowed structs

### Phase 4: Modules, crates and tests

- **U13** Modules and visibility
- **U14** Workspaces and crate boundaries
- **U15** Tests, and what a good test is

### Phase 5: Types, traits and generics

- **U16** Newtypes and the invariant boundary
- **U17** Traits versus Go interfaces
- **U18** Generics versus dyn
- **U19** Traits as a testing seam
- **U20** Serde, derive macros and the orphan rule

### Phase 6: No Go intuition and no worked example

- **U21** Shared ownership: Rc and Arc
- **U22** Interior mutability: Cell and RefCell
- **U23** Concurrency: threads, Send and Sync

### Phase 7: How the bytes reach the hardware

- **U24** How a keyboard talks: USB, HID and reports
- **U25** The two things called a shim
- **U26** Capture and diff methodology
- **U27** State diffing, the other way to find out
- **U28** Golden testing against real traffic
- **U29** The write path: from a flag to bytes on the wire
- **U30** Does it survive a power cycle?

### Phase 8: Graduation

- **U31** Build a complete CLI
- **U32** Shipping it
- **U33** Critique the reference
