# Rust Learning Guide: Design

Date: 2026-08-28
Status: draft, awaiting review

## 1. Goal

Iain can write Rust unaided. Concretely, at the end he can sit down with no
agent help, implement a small complete CLI in Rust, and have it compile and pass
clippy without guessing. As a direct consequence he can also read a diff from
`rust-implementer` and judge whether the design, the error handling and the
tests are actually good.

He is already fluent in another language. This guide therefore skips syntax,
control flow, functions and testing-as-a-concept. It goes straight at the four
things that bite people coming from a garbage-collected language:

1. Ownership and moves
2. Borrowing and lifetimes
3. Traits and generics instead of inheritance
4. `Result` and `Option` instead of exceptions and nulls

## 2. Hard constraints

These are not negotiable and every later decision follows from them.

1. **`~/projects/keyboard-cli` is read-only, and that includes builds.**
   It is actively developed and maintained with agents, and a second session may
   be working in it at any moment. Nothing in this project ever writes to it.
   Read with `cat`, `grep`, `git log` and `git show`. Never run `cargo` in that
   directory: it writes to `target/` and takes the Cargo build lock, which
   interferes with whoever is building in there. If a unit needs to see the code
   compile, copy the snippet into the sandbox and build it there.
2. **All practice happens in a separate sandbox repo**, `~/projects/rust-lab`.
   No shared state with `keyboard-cli` beyond reading it.
3. **Claude may not write Rust in the sandbox.** Claude explains, hints, asks
   questions and reviews finished work. Iain types every line of Rust.
4. **The schedule is irregular.** There is no weekly cadence. Every unit must be
   resumable cold after an arbitrary gap, so all state lives on disk, never in a
   chat session or in Iain's head.

## 3. Approach

The guide is a concept spine with `keyboard-cli` as the worked example, and a
mirror-and-diff loop as the practice mechanism.

### 3.1 Concept spine, not a codebase tour

Units are ordered by concept difficulty, not by the layout of `keyboard-cli`.
Reading the repo front to back would teach lifetimes before ownership was solid,
and would mean absorbing style from code Iain cannot yet grade.

### 3.2 The Rust Book supplies the explanations

Each unit points at the relevant Rust Book chapter rather than restating it. The
value added here is the ordering, the skipping, the pointers into real code, and
the exercises. Not tutorial prose that already exists and is better.

### 3.3 Mirror and diff

This is the core loop and it solves the hardest problem in solo learning, which
is having no grader.

1. Read the requirement, stated in plain English. Do not read the code.
2. Implement it in the sandbox, unaided.
3. Then open the equivalent code in `keyboard-cli` and compare.
4. For every difference ask: is theirs better, is mine better, or is it taste?
5. Write the answer down in `docs/critiques/`.

Step 4 is the exact review judgement Iain currently lacks. He earns it by having
tried the problem first. Nobody can meaningfully critique a solution to a problem
they have never attempted.

## 4. Sandbox layout

```
~/projects/rust-lab/
  Cargo.toml              workspace, members = units/*
  CLAUDE.md               the agent contract in prose
  GUIDE.md                index of all units, the map
  PROGRESS.md             current state, updated as units complete
  .claude/settings.json   the hard denies
  docs/
    superpowers/specs/    this document
    critiques/            written comparisons, one per mirror exercise
  briefs/
    u01-ownership-moves.md  the unit brief, six sections. Claude writes these.
  units/
    u01-ownership-moves/    a crate Iain creates with cargo new. Claude denied.
  scripts/
    check-pointers.sh       staleness check against keyboard-cli
```

Briefs and crates are deliberately kept in separate trees. If a brief lived
inside its unit directory, Claude writing that brief would create a directory
that the workspace glob `units/*` would then try to build as a crate, and the
whole workspace would fail until Iain created the source. Splitting them means
Claude can write every brief up front while `units/` stays empty until Iain
starts work. It also makes the deny rule a simple `units/**` with no exceptions.

A Cargo workspace with one crate per unit means `cargo test` at the root
instantly answers "does everything I did before still pass" after a three week
gap. That is the cheapest possible re-entry signal.

## 5. Agent policy

Chosen option: deny writes, allow review.

### 5.1 Denies

`.claude/settings.json` in the sandbox denies:

1. `Edit` and `Write` on `units/**`, the whole tree, no exceptions
2. `Bash` commands that would write into `units/`
3. `Edit` and `Write` on `/home/iainbrux/projects/keyboard-cli/**`
4. The implementer agents by name: `rust-implementer` and
   `algorithms-implementer`

Rule 3 is belt and braces on top of the read-only constraint. It is also why
there is no symlink to `keyboard-cli` inside the sandbox: a symlink creates a
second path to the same files, permission rules match on the path string, and a
deny on the real path would not reliably match a write through the link. That
would quietly reopen the write hole on the one repo that must never be touched.

### 5.2 What is still allowed

1. Reading anything, in both repos.
2. Explaining concepts, answering questions, working through compiler errors
   with Iain without typing the fix.
3. Reviewing Rust that Iain has already written, including dispatching a
   reviewer agent at finished work.
4. Writing everything outside `units/`: briefs, `GUIDE.md`, `PROGRESS.md`,
   scripts and the workspace `Cargo.toml`.

### 5.3 One consequence worth stating

Because `units/**` is denied outright, Claude cannot even scaffold a unit crate.
Every brief therefore opens by telling Iain to run `cargo new --lib` himself.
This is deliberate. The first act of every unit is typing something.

### 5.4 Open item

The exact `settings.json` syntax for denying a subagent by name needs verifying
against the installed Claude Code version before it is relied on. Do not assume
it. If the deny cannot be expressed, the prose contract in `CLAUDE.md` carries
that part instead and the file denies remain the real enforcement.

## 6. Unit format

Every unit is one file in `briefs/` with the same six sections. The format is what
makes cold restarts work.

1. **Prerequisites.** Which units must be done first, named explicitly. Never
   "the previous unit".
2. **Concept.** A pointer to the Rust Book chapter, plus two or three sentences
   on what to watch for given Iain already programs.
3. **Worked example.** A crate and symbol in `keyboard-cli` to go and read, with
   a note on what makes it a good example.
4. **Exercise.** The mirror problem, stated as requirements only. No code shown.
5. **Compare and critique.** Which file to diff against and what to look for.
   Output goes in `docs/critiques/`.
6. **Self-check.** Two or three "you should be able to explain X without
   looking" questions.

## 7. Curriculum

Twenty-one units. This is more than the twelve to eighteen estimated during
brainstorming, and the units are deliberately smaller as a result. Small units
suit an irregular schedule better than large ones: a unit you can finish in one
sitting gets finished.

All pointers below were verified against `keyboard-cli` on 2026-08-28.

### Phase 0: Setup

- **U00 Sandbox and toolchain.** Cargo, workspaces, `cargo test`, `cargo clippy`.
  Read the shape of the `keyboard-cli` workspace without reading any code.

### Phase 1: Ownership and moves

- **U01 Ownership, moves, Copy.** Worked example: `wh_proto::value::Um`, a
  `Copy` newtype over `u16` whose `to_mm(self)` takes self by value.
- **U02 Owned versus borrowed returns.** Worked example: the contrast pair in
  `wh_proto::keys`, where `builtin_group` returns an owned `Option<Vec<u8>>` and
  `name_for_usage` returns a borrowed `Option<&'static str>`. Same file, same
  shape, different ownership decision, with a real reason for each.
- **U03 Box and the heap.** Worked example: `DeviceError::Batch` and
  `DeviceError::NotPersisted` in `wh_device::transport`, which box their `source`
  because a recursive enum has no fixed size otherwise.

### Phase 2: Borrowing and lifetimes

- **U04 References and the borrow rules.** Worked example:
  `Session::roundtrip(&mut self, req: &[u8; 64])` in `wh_device::session`.
- **U05 Borrowing from an input buffer.** The flagship mirror exercise. Worked
  example: `wh_proto::frame`, specifically `Reply<'a> { payload: &'a [u8] }` and
  `parse(report: &[u8]) -> Result<Reply<'_>, FrameError>`.
  Exercise: implement checksum, frame and parse from the protocol requirements
  alone. It is a pure function over bytes with no I/O, it is fully testable, and
  the lifetime exists for a real reason rather than as an exercise.
- **U06 Static strings and borrowed structs.** Worked examples:
  `wh_proto::keys::TABLE` as a `&[(&str, u8)]` const table, and the local
  `struct Cfg<'a> { groups: &'a HashMap<String, Vec<u8>> }` inside
  `wh_config::store`, which borrows rather than clones in order to serialise.

### Phase 3: Errors

- **U07 Option, Result and the question mark operator.** Worked examples:
  `keys::usage_for_name` and `value::Um::from_mm`.
- **U08 Error enums with thiserror.** Worked example: `frame::FrameError`, six
  variants including the struct variant `BadChecksum { got, want }`, each with a
  message written for a human.
- **U09 Layering errors across crates.** Worked example:
  `DeviceError::Frame(#[from] wh_proto::frame::FrameError)` for automatic
  conversion, and the `Batch` and `NotPersisted` variants that carry how many
  frames already reached the device. Those two are unusually good error design
  and make a strong critique target: the error tells the user what state their
  hardware is actually in.

### Phase 4: Traits and generics

- **U10 Defining and implementing traits, and the derive traits.** Worked
  examples: `pub trait Transport` in `wh_device::transport`, and the derive list
  on `Um`, which is `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord`.
- **U11 Generics versus dyn.** Worked examples: `Session<T: Transport>` and the
  roughly ten `<T: Transport>` functions in `wh_device::ops`, against
  `impl Transport for Box<dyn Transport>`. That impl carries a doc comment
  explaining exactly why both exist in one codebase, which is rare and worth
  reading closely.
- **U12 Traits as a testing seam.** Worked examples: `ReplayTransport` in
  `wh_device::replay` and `FlakyTransport` in the `wh_device::session` tests.
  This is the unit that answers "why would I make a trait at all", because the
  answer here is visible: test the whole protocol stack with no keyboard plugged
  in.

### Phase 5: Modules, crates and tests

- **U13 Modules and visibility.** Worked example: the nested `pub mod cmd`,
  `pub mod layout` and `pub mod order` inside `wh_proto::cmds`.
- **U14 Workspaces and crate boundaries.** Worked example: the four crate split,
  and specifically why `wh-proto` contains no I/O at all. That single decision is
  what makes `ReplayTransport` possible.
- **U15 Unit tests, integration tests, and what a good test is.** Worked
  examples: `#[cfg(test)] mod tests` inside `frame.rs` against the integration
  test at `crates/wh-cli/tests/dump.rs`. Read
  `frame::tests::checksum_pins_last_payload_byte_term` closely. It exists
  specifically so that deleting a term from the checksum would fail the suite.
  That is the difference between a test and a test that catches something.

### Phase 6: Concepts absent from the reference

These have no worked example in `keyboard-cli`, which itself is worth noticing.
Book and scratch crate only.

- **U16 Shared ownership: Rc and Arc.**
- **U17 Interior mutability: Cell and RefCell.**
- **U18 Async, taster only.** Optional. Skip unless a real need appears.

### Phase 7: Graduation

- **U19 Build a complete CLI.** In the sandbox, unaided: clap subcommands, a
  config file loaded and saved, typed errors, unit and integration tests. It
  mirrors the shape of `wh-cli` without copying it.
- **U20 Critique the reference.** Read `wh-device` and `wh-cli` properly and
  write a critique: what is well designed, what you would do differently, what
  you still do not understand. This document is the actual proof of the goal.
  Being able to write it is the thing that cannot currently be done.

## 8. Handling drift

`keyboard-cli` is actively developed and has not finished v0.1. Its code will
move under this guide. Three mitigations, no pinning:

1. Cite by crate and symbol, never by line number.
2. `scripts/check-pointers.sh` reads a machine-readable reference line from every
   unit brief, greps `keyboard-cli` for each cited symbol, and reports any that
   have vanished. Drift surfaces as a to-fix list instead of as confusion.
3. Run that script on returning after a gap. It is part of the re-entry ritual.

Expect the repo to be mid-edit. During the writing of this spec it moved from
`main` onto a feature branch, gained two commits and had three dirty files, all
inside forty minutes. Units must therefore never assume a clean tree or a
particular branch. Read whatever is on disk, and if a cited symbol has moved,
`git log -S <symbol>` finds where it went.

Drift is also an asset, not only a cost. While the guide runs, `keyboard-cli`
keeps receiving agent-written Rust. Once Iain reaches Phase 4, a recent diff from
that repo becomes a live review exercise with no authoring effort.

## 9. Resumability

The re-entry ritual, documented at the top of `GUIDE.md`:

1. Read `PROGRESS.md` to find the current unit.
2. Run `cargo test` at the workspace root to confirm past units still pass.
3. Run `scripts/check-pointers.sh` to catch reference drift.
4. Open the current unit brief and read its Prerequisites section.

`PROGRESS.md` holds a table of unit, status, date completed, and a free text note
on where the sticking point was. The note field matters more than the status:
returning cold after three weeks, the useful information is what confused you,
not that you finished.

## 10. Known gaps and risks

1. **No shared ownership or interior mutability in the reference.** `Rc`, `Arc`
   and `RefCell` appear nowhere in `keyboard-cli`. Phase 6 has no worked example
   and is weaker as a result.
2. **No async in the reference.** Same problem, which is why U18 is optional.
3. **Rust Book pointers will age.** Accepted. Fix them when they break rather
   than pinning to a version that goes stale in a different way.
4. **The agent deny may not be fully expressible.** See section 5.4.
5. **Motivation risk.** Twenty units with no schedule can stall. The mitigation
   is that units are small, self-contained and individually finishable. There is
   no dependency chain long enough that stalling loses everything.

## 11. Out of scope

1. Any change to `keyboard-cli`, of any kind, for any reason.
2. Teaching general programming. Fluency in another language is assumed.
3. Exhaustive coverage of the language. Macros, unsafe, FFI and the wider
   ecosystem are deliberately excluded. They can be a later guide.
4. Any schedule, deadline or pace target.
