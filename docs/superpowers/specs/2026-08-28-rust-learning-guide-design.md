# Rust Learning Guide: Design

Date: 2026-08-28
Status: draft, awaiting review
Revision: 3, added the write and persistence units to Phase 7

## 1. Goal

Iain can write Rust unaided. Concretely, at the end he can sit down with no
agent help, implement a small complete CLI in Rust, and have it compile and pass
clippy without guessing. As a direct consequence he can also read a diff from
`rust-implementer` and judge whether the design, the error handling and the
tests are actually good.

## 2. The starting point: Go

Iain has a working knowledge of Go. This is the single most important input to
the design, because Go is close to the best possible background for learning
Rust. It changes what the guide teaches, what it skips, and where it slows down.

### 2.1 What transfers for free

These need naming once and then never teaching:

1. **Pointers.** Go has `&x` and `*p`. Rust uses the same syntax for the same
   operations.
2. **Errors as values.** Go returns `(T, error)` and checks `if err != nil`.
   Rust's `Result<T, E>` is the same model with the compiler enforcing the check.
3. **Structs with methods.** Go method receivers map onto Rust `impl` blocks.
4. **Interfaces.** Rust traits are the same concept.
5. **Slices.** Go's `[]byte` and Rust's `&[u8]` are both a pointer and a length.

### 2.2 What is genuinely new

The whole difficulty of this guide lives in this short list:

1. **Ownership, moves and lifetimes.** Go's garbage collector makes all of this
   invisible. This is the one large new idea and it gets the most units.
2. **`&T` versus `&mut T`.** Go has one pointer type. Rust splits it into shared
   and exclusive, and that split is most of the borrow checker.
3. **Macros and the `!` suffix.** Go has nothing comparable.
4. **Pattern matching.** `match`, `if let`, and the fact that `&` means the
   opposite thing inside a pattern to what it means in an expression.
5. **Shared ownership without a GC.** `Rc`, `Arc`, `RefCell`. Go hides this
   entirely behind the collector and channels, so there is no intuition to
   build on. See section 8.

### 2.3 Where Go actively misleads

Traps to call out explicitly, because a confident wrong intuition costs more
than no intuition:

1. **`&x` looks identical and behaves differently.** In Go the collector keeps
   `x` alive for as long as any pointer to it exists. In Rust the compiler
   instead proves the reference does not outlive `x`, and rejects the program if
   it cannot. Same syntax, different contract.
2. **Interfaces are satisfied implicitly in Go, explicitly in Rust.** Rust needs
   `impl Trait for Type` written out. Nothing is inferred.
3. **Go interface values are always dynamically dispatched.** Rust defaults to
   generics, which are monomorphised at compile time. `dyn Trait` is the
   Go-shaped option and is the exception, not the default.
4. **Go's zero values versus Rust's `Option`.** There is no nil to fall back on.
   Absence is a type, not a value.
5. **`defer` versus `Drop`.** Rust cleans up when a value goes out of scope,
   automatically and by type, not by a statement you remember to write.

### 2.4 The three questions asked on day one

These came up unprompted and are treated as first-class content, not footnotes,
because they block reading the reference code at all:

1. What `&` and `*` do, and why `&` in a pattern means the opposite of `&` in an
   expression. Covered in U06.
2. What `!` does. It is three unrelated things: macro invocation, boolean NOT,
   and the never type. Covered in U01.
3. What `?` does. Early return with automatic error conversion, which is the
   direct replacement for `if err != nil`. Covered in U10.

## 3. Hard constraints

1. **`~/projects/keyboard-cli` is read-only, and that includes builds.**
   It is actively developed and maintained with agents, and a second session may
   be working in it at any moment. Nothing in this project ever writes to it.
   Read with `cat`, `grep`, `git log` and `git show`. Never run `cargo` in that
   directory: it writes to `target/` and takes the Cargo build lock, which
   interferes with whoever is building in there. If a unit needs to see the code
   compile, copy the snippet into the sandbox and build it there.
2. **All practice happens in a separate sandbox repo**, `~/projects/rust-lab`.
   No shared state with `keyboard-cli` beyond reading it.
3. **HID captures are never copied into any repository.** The durable set lives
   at `~/wh-captures` and a working copy sits in `keyboard-cli/captures`, which
   is gitignored. They carry the device serial number. Phase 7 reads them in
   place with `cat`, `jq` and short scripts. Nothing copies a `.jsonl` into
   `rust-lab`, which is a GitHub repository even though it is private.
4. **Claude may not write Rust in the sandbox.** Claude explains, hints, asks
   questions and reviews finished work. Iain types every line of Rust.
5. **The schedule is irregular.** There is no weekly cadence. Every unit must be
   resumable cold after an arbitrary gap, so all state lives on disk, never in a
   chat session or in Iain's head.
6. **The keyboard is never connected to, and nothing is ever written to it.**
   Every unit, including the write and persistence units U26 and U27, runs
   against a simulated device: the recorded captures in `~/wh-captures`, replayed
   through the same `Transport` trait the real hardware sits behind. No exercise
   opens a HID device, sends a report or asks Iain to plug anything in. This is a
   safety rule, not a convenience one. A bad write reaches real non-volatile
   memory on a real board, the failure mode is a keyboard that no longer behaves,
   and the captures took a session with the vendor configurator open to obtain
   and would be painful to retake. Simulation costs nothing here, because
   `wh_device::replay::ReplayTransport` already exists and is how `keyboard-cli`
   tests its own write path with no keyboard attached.

## 4. Approach

A concept spine with `keyboard-cli` as the worked example, a Go translation
layer running through every unit, and a mirror-and-diff loop as the practice
mechanism.

### 4.1 Concept spine, not a codebase tour

Units are ordered by concept difficulty, not by the layout of `keyboard-cli`.
Reading the repo front to back would teach lifetimes before ownership was solid,
and would mean absorbing style from code Iain cannot yet grade.

### 4.2 The Rust Book supplies the explanations

Each unit points at the relevant Rust Book chapter rather than restating it. The
value added here is the ordering, the skipping, the Go translation, the pointers
into real code, and the exercises. Not tutorial prose that already exists and is
better.

### 4.3 Every unit is framed against Go

Each unit opens with what transfers from Go and what misleads. This is not
decoration. Learning is faster when a new idea is attached to an existing one,
and it is faster still when the places the analogy breaks are named up front
rather than discovered through a compiler error at 10pm.

### 4.4 Mirror and diff

The core loop, and the answer to the hardest problem in solo learning, which is
having no grader.

1. Read the requirement, stated in plain English. Do not read the code.
2. Implement it in the sandbox, unaided.
3. Then open the equivalent code in `keyboard-cli` and compare.
4. For every difference ask: is theirs better, is mine better, or is it taste?
5. Write the answer down in `docs/critiques/`.

Step 4 is the exact review judgement Iain currently lacks. He earns it by having
tried the problem first. Nobody can meaningfully critique a solution to a problem
they have never attempted.

## 5. Sandbox layout

```
~/projects/rust-lab/
  Cargo.toml              workspace, members = units/*
  CLAUDE.md               the agent contract in prose
  GUIDE.md                index of all units, the map
  PROGRESS.md             current state, updated as units complete
  GO-TO-RUST.md           the translation table, see section 7
  .claude/settings.json   the hard denies
  docs/
    superpowers/specs/    this document
    critiques/            written comparisons, one per mirror exercise
  briefs/
    u01-reading-rust.md   the unit brief, seven sections. Claude writes these.
  units/
    u01-reading-rust/     a crate Iain creates with cargo new. Claude denied.
  scripts/
    check-pointers.sh     staleness check against keyboard-cli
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

## 6. Agent policy

Chosen option: deny writes, allow review.

### 6.1 Denies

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

### 6.2 What is still allowed

1. Reading anything, in both repos.
2. Explaining concepts, answering questions, working through compiler errors
   with Iain without typing the fix. Explaining syntax with a two-line example is
   explanation, not implementation, and is allowed.
3. Reviewing Rust that Iain has already written, including dispatching a
   reviewer agent at finished work.
4. Writing everything outside `units/`: briefs, `GUIDE.md`, `PROGRESS.md`,
   `GO-TO-RUST.md`, scripts and the workspace `Cargo.toml`.

### 6.3 One consequence worth stating

Because `units/**` is denied outright, Claude cannot even scaffold a unit crate.
Every brief therefore opens by telling Iain to run `cargo new --lib` himself.
This is deliberate. The first act of every unit is typing something.

### 6.4 Open item

The exact `settings.json` syntax for denying a subagent by name needs verifying
against the installed Claude Code version before it is relied on. Do not assume
it. If the deny cannot be expressed, the prose contract in `CLAUDE.md` carries
that part instead and the file denies remain the real enforcement.

## 7. GO-TO-RUST.md

A standing reference at the repo root, written once and linked from every unit.
Not a unit itself, because it is looked things up in rather than worked through.

Contents, one row each, Go on the left and Rust on the right with a note on
where the analogy breaks:

1. `&x` and `*p`, and the pattern versus expression trap
2. `*T` versus `&T` and `&mut T`
3. `[]byte` versus `&[u8]` and `Vec<u8>`
4. `(T, error)` versus `Result<T, E>`
5. `if err != nil` versus `?`
6. `nil` and zero values versus `Option<T>`
7. `interface` versus `trait`, implicit versus explicit satisfaction
8. `interface{}` dispatch versus generics and `dyn Trait`
9. `defer` versus `Drop`
10. `struct` methods versus `impl` blocks
11. `package` versus `mod` and crate
12. goroutines and channels versus threads, `Send` and `Sync`
13. `panic` and `recover` versus `panic!` and `Result`
14. `go test` versus `#[test]` and `cargo test`
15. Macros, which have no Go equivalent at all

## 8. Unit format

Every unit is one file in `briefs/` with the same seven sections. The format is
what makes cold restarts work.

1. **Prerequisites.** Which units must be done first, named explicitly. Never
   "the previous unit".
2. **Coming from Go.** What transfers, what misleads, in three or four lines.
   Links into `GO-TO-RUST.md`.
3. **Concept.** A pointer to the Rust Book chapter, plus two or three sentences
   on what to watch for.
4. **Worked example.** A crate and symbol in `keyboard-cli` to go and read, with
   a note on what makes it a good example.
5. **Exercise.** The mirror problem, stated as requirements only. No code shown.
6. **Compare and critique.** Which file to diff against and what to look for.
   Output goes in `docs/critiques/`.
7. **Self-check.** Two or three "you should be able to explain X without
   looking" questions.

## 9. Curriculum

Thirty units, U00 to U29, across nine phases. All pointers below were
verified against `keyboard-cli` on 2026-08-28, and the Phase 7 protocol claims
were verified against the captures in `~/wh-captures` on the same date. The two
write and persistence units, U26 and U27, were verified on 2026-08-29.

The shape follows directly from section 2. Phases 1 and 2 are the largest
because ownership and the `&T` versus `&mut T` split are the only genuinely new
large ideas. Phases 3, 4 and 5 are shorter than they would be for a non-Go
programmer, because errors as values, interfaces and packages all transfer.
Phase 6 is longer than originally planned, because Go's collector means there is
no shared-ownership intuition to build on and the reference repo has no example.

### Phase 0: Setup and reading

- **U00 Sandbox and toolchain.** Cargo, workspaces, `cargo test`, `cargo clippy`.
  Read the shape of the `keyboard-cli` workspace without reading any code.
- **U01 The syntax Go does not have.** A decoder ring, so the reference code is
  readable from day one. Covers `!` in all three of its meanings (macro
  invocation, boolean NOT, the never type), `?` at a glance, `#[...]`
  attributes, `impl` blocks, and `match` and `if let`. Worked examples:
  `unreachable!` in `wh_proto::keys`, `assert_eq!` throughout the tests, and the
  `#[derive(...)]` and `#[error(...)]` attributes on `wh_proto::value::ValueError`.
  No mirror exercise. The output is being able to read, not to write.

### Phase 1: Ownership and moves

The one large idea Go does not have. Go's collector makes ownership invisible.

- **U02 Ownership, moves and Copy.** Worked example: `wh_proto::value::Um`, a
  `Copy` newtype over `u16` whose `to_mm(self)` takes self by value.
- **U03 Owned versus borrowed returns.** Worked example: the contrast pair in
  `wh_proto::keys`, where `builtin_group` returns an owned `Option<Vec<u8>>` and
  `name_for_usage` returns a borrowed `Option<&'static str>`. Same file, same
  shape, different ownership decision, with a real reason for each. In Go both
  would be a slice and a string and the distinction would not exist.
- **U04 Box and the heap.** Worked example: `DeviceError::Batch` and
  `DeviceError::NotPersisted` in `wh_device::transport`, which box their `source`
  because a recursive enum has no fixed size otherwise.

### Phase 2: References, borrowing and lifetimes

Go gives a head start on the syntax and none at all on the rules.

- **U05 `&T` versus `&mut T`.** The split Go does not have. Many shared readers,
  or one exclusive writer, never both. Worked example:
  `Session::roundtrip(&mut self, req: &[u8; 64])` in `wh_device::session`, where
  both kinds appear in one signature and each is the right choice.
- **U06 `&` and `*` in expressions versus patterns.** Directly answers the day
  one question. In an expression `&` adds a reference and `*` removes one. In a
  pattern the meanings invert: `&` destructures a reference away. Worked example:
  `if let Some(&last) = payload.last()` in `wh_proto::frame::checksum`, where
  `payload.last()` yields `Option<&u8>` and the pattern binds `last` as a plain
  `u8`. This trips up almost everyone and it is in the very first function of the
  flagship exercise, so it is taught immediately before it.
- **U07 Borrowing from an input buffer, and lifetimes.** The flagship mirror
  exercise. Worked example: `wh_proto::frame`, specifically
  `Reply<'a> { payload: &'a [u8] }` and
  `parse(report: &[u8]) -> Result<Reply<'_>, FrameError>`.
  Exercise: implement checksum, frame and parse from the protocol requirements
  alone. It is a pure function over bytes with no I/O, it is fully testable, and
  the lifetime exists for a real reason rather than as an exercise. In Go this
  would be a `[]byte` sub-slice and the collector would handle the rest, so the
  lifetime annotation is exactly the delta being taught.
- **U08 Static strings and borrowed structs.** Worked examples:
  `wh_proto::keys::TABLE` as a `&[(&str, u8)]` const table, and the local
  `struct Cfg<'a> { groups: &'a HashMap<String, Vec<u8>> }` inside
  `wh_config::store`, which borrows rather than clones in order to serialise.

### Phase 3: Errors

Go transfers well here. The model is already familiar, so this phase teaches the
ergonomics rather than the concept.

- **U09 Option and Result.** Against Go's `(T, error)` and zero values. The new
  idea is that absence is a type, not a nil. Worked examples:
  `keys::usage_for_name` and `value::Um::from_mm`.
- **U10 The `?` operator.** Directly answers the day one question. `?` is
  `if err != nil { return err }` plus an automatic type conversion, in one
  character. Teach that the conversion is a real `From` call, not magic, because
  that is what makes U12 comprehensible.
- **U11 Error enums with thiserror.** Worked example: `frame::FrameError`, six
  variants including the struct variant `BadChecksum { got, want }`, each with a
  message written for a human. Go would use `fmt.Errorf` and lose the structure.
- **U12 Layering errors across crates.** Worked example:
  `DeviceError::Frame(#[from] wh_proto::frame::FrameError)`, which is what makes
  `?` convert a `FrameError` into a `DeviceError` with no code. Then the `Batch`
  and `NotPersisted` variants, which carry how many frames already reached the
  device. Those two are unusually good error design and make a strong critique
  target: the error tells the user what state their hardware is actually in.

### Phase 4: Traits and generics

Go interfaces transfer almost directly, so this is shorter than it would
otherwise be. The deltas are explicitness and dispatch.

- **U13 Traits versus Go interfaces.** The concept is familiar. The delta is that
  `impl Trait for Type` must be written out, nothing is inferred. Also covers the
  derive traits, which Go has no equivalent of. Worked examples:
  `pub trait Transport` in `wh_device::transport`, and the derive list on `Um`,
  which is `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord`.
- **U14 Generics versus dyn.** In Go every interface value is dynamically
  dispatched. In Rust the default is generics, monomorphised at compile time,
  and `dyn Trait` is the opt-in Go-shaped alternative. Worked examples:
  `Session<T: Transport>` and the roughly ten `<T: Transport>` functions in
  `wh_device::ops`, against `impl Transport for Box<dyn Transport>`. That impl
  carries a doc comment explaining exactly why both exist in one codebase, which
  is rare and worth reading closely.
- **U15 Traits as a testing seam.** Worked examples: `ReplayTransport` in
  `wh_device::replay` and `FlakyTransport` in the `wh_device::session` tests.
  This is the same pattern as accepting an interface in Go to fake it in tests,
  so the idea lands immediately. The point of the unit is seeing it done well:
  the whole protocol stack is tested with no keyboard plugged in.

### Phase 5: Modules, crates and tests

- **U16 Modules and visibility.** Against Go packages and capitalised exports.
  Worked example: the nested `pub mod cmd`, `pub mod layout` and `pub mod order`
  inside `wh_proto::cmds`.
- **U17 Workspaces and crate boundaries.** Worked example: the four crate split,
  and specifically why `wh-proto` contains no I/O at all. That single decision is
  what makes `ReplayTransport` possible.
- **U18 Tests, and what a good test is.** Worked examples: `#[cfg(test)] mod
  tests` inside `frame.rs`, which is a Go programmer's first surprise since tests
  live in the same file rather than a `_test.go` sibling, against the integration
  test at `crates/wh-cli/tests/dump.rs`. Read
  `frame::tests::checksum_pins_last_payload_byte_term` closely. It exists
  specifically so that deleting a term from the checksum would fail the suite.
  That is the difference between a test and a test that catches something.

### Phase 6: No Go intuition and no worked example

Expanded from the original plan. These concepts are hidden by Go's collector and
runtime, and `keyboard-cli` uses none of them, so this phase has neither an
analogy nor an example to lean on. It gets more support, not less: worked
examples must be written into the briefs themselves.

- **U19 Shared ownership: Rc and Arc.** Why a garbage collector's job becomes a
  type when there is no collector.
- **U20 Interior mutability: Cell and RefCell.** Mutation through a shared
  reference, and why the borrow rules move from compile time to run time.
- **U21 Concurrency: threads, Send and Sync.** Against goroutines and channels.
  Included because Go fluency guarantees this question gets asked, and because
  `Send` and `Sync` are the payoff for everything in Phases 1 and 2. Optional in
  the sense that it can be deferred, not skipped.

### Phase 7: How the bytes reach the hardware

The most motivating material available, because it is the reason the repository
exists. It is also a distinct skill from learning Rust: this phase teaches
protocol reverse engineering, using Rust as the tool. It sits before graduation
because U29 critiques `wh-device`, which is the hardware layer, and that critique
would be hollow without it.

No unit in this phase requires the keyboard, or a build of `keyboard-cli`. Every
exercise runs against the recorded captures, and nothing in this phase ever sends
a byte to real hardware. See hard constraint 6. This matters most in U26 and U27,
which are about writing: the point is to understand the write path completely
while never once performing a write on the device.

- **U22 How a keyboard talks: USB, HID and reports.** Report descriptors, usage
  pages, and why a vendor puts its configuration channel on a private usage page
  rather than the standard keyboard one. Worked example: `wh_device::hid`,
  specifically `IDS` as the (vendor id, product id) pairs, `USAGE_PAGE` of
  `0xFFA0` and `USAGE` of `0x01`. That page number is in the vendor-defined
  range, which is exactly why the configurator can talk to the board without the
  operating system treating the traffic as keystrokes.
- **U23 The two things called a shim.** They are unrelated and the shared name
  causes real confusion.
  1. A **platform** shim: `bin/wh`, three lines of bash that exec a Windows
     `.exe` because the keyboard is on the Windows host and WSL cannot see USB.
     Read alongside `.cargo/config.toml` and its `x86_64-pc-windows-gnu` linker.
  2. An **interception** shim: `capture/hid-shim.js`, which replaces
     `HIDDevice.prototype.sendReport` with a wrapper that logs the bytes and then
     calls the original. This is how the protocol was obtained at all. Read its
     header comment on why `ArrayBuffer.isView` is the correct discriminator and
     why a view's `byteOffset` must be read explicitly. Both are real bugs that
     silently log the wrong bytes.
- **U24 Capture and diff methodology.** The transferable skill, and it applies
  to a mouse, a headset or anything else with a vendor configurator. Five steps:
  find the vendor's own software, get between it and the device, drive one single
  variable per capture, diff the captures to locate meaning, then prove the codec
  against the recording. Worked example: `capture/README.md`, which is emphatic
  about the one-variable rule and explains why.
  Exercise: diff `rt-on-w-0.5.jsonl` against `rt-off-w.jsonl` in `~/wh-captures`
  and locate, unaided, the byte that carries the travel distance. No Rust
  required, and it is the single best demonstration of why step three matters.
- **U25 Golden testing against real traffic.** Worked example:
  `crates/wh-proto/tests/golden.rs`, which replays captures through the parser
  and checks it agrees with what the device actually said. Three findings from
  the captures are given as worked analysis, because each teaches something:
  1. All 1224 frames recompute correctly against `frame::checksum`. The codec
     is right, and this is what "verified" should mean.
  2. A reply's command byte is always the request's with the high bit set, over
     612 exchanges with no exceptions. This convention is not written down
     anywhere in the repository. Finding it is what capture analysis is for.
  3. The padding trap. One sampled frame pads with `0xFF` while `frame.rs` pads
     with `0x00`, which reads as a mismatch. Across all 612 outgoing frames, 603
     pad with `0x00` and only 9 with `0xFF`, so there is no bug. **n=1 is not a
     pattern** is the most important habit in this work, and this is a real
     instance of it nearly producing a wrong conclusion.
- **U26 The write path: from a flag to bytes on the wire.** Reading is safe and
  writing is not, so this unit follows one settings change all the way down.
  Trace `wh set rt --keys w --set 0.5` from `wh_cli::run` into
  `wh_device::ops::rt_records`, into `wh_proto::cmds::write_key_records`, into
  `Session::roundtrip_many`, and out through `Transport::send`. Three things to
  take from it, all of them Rust design decisions rather than protocol facts:
  1. **Read before write.** `rt_records` reads each key's current MODE so that
     it can preserve the `advanced` nibble, the `high` byte and the
     `RtContinuous` variant. Writing a whole value when you only own part of it
     is silent data loss, and it happens on every single tweak until someone
     notices. The doc comment on that function argues the case at length and is
     a strong critique target.
  2. **Building is separate from sending.** `rt_records` returns
     `Vec<KeyRecord>` and sends nothing at all. That split is the only reason a
     dry run is possible. It is the same instinct as returning a value instead
     of performing an effect, and it is what makes the write path testable
     without a keyboard.
  3. **Batching and partial failure.** `write_records` uses
     `Session::roundtrip_many` rather than a hand rolled send loop, so a failure
     at frame seven of twelve reports
     `DeviceError::Batch { index, total, applied }` instead of a bare timeout.
     The user learns how far the write got.
  Exercise: from the protocol requirements alone, build the record list for a
  settings change and encode it into frames. Pure functions, unit tests, no
  device and nothing sent. If a later exercise wants to see a whole write
  sequence run end to end, it runs against a replayed capture, the way
  `wh_device::replay::ReplayTransport` does it, and never against the board.
- **U27 Does it survive a power cycle?** The persistence question, and the
  honest answer to it.
  1. **Volatile versus non-volatile.** A setting can be live on the board and
     still vanish when the cable is pulled. Applied and saved are two different
     states, and only one of them survives.
  2. **The order that is never sent.** `wh_proto::cmds::order::SAVE` is `0x02`,
     named `ORDER_TYPE_SAVING_PARAMETER` after the vendor's own code. `wh-device`
     never sends it. Across all 1224 captured frames, covering nine scenarios and
     five complete write sequences, the vendor configurator never sent one
     either. So the code does not send it, and it also does not claim the board
     persists on its own. Both halves matter: it refuses to guess, and it writes
     the unknown down where the next reader will find it.
  3. **Blast radius.** A batch that dies at frame seven of twelve leaves the
     device in a state that neither the user nor the code chose. Compare with
     `wh_config::store`, which meets the same problem one layer up and solves it:
     write to a temp file, then rename, because a filesystem offers an atomic
     swap. A keyboard offers no rename. That is the whole reason the host side
     can prevent a half written state and the device side can only report one.
     `DeviceError::NotPersisted` was an earlier attempt at that report and is
     being removed as this is written, so read it with `git log -S NotPersisted`
     rather than expecting to find it on disk. The decision is the lesson, not
     the variant.
  4. **On another device.** A mouse or a headset changes the usage page, the
     report length and the command bytes. It changes none of the above. You still
     cannot tell applied from saved without measuring it, and you still cannot
     make a multi frame write atomic.
  Exercise: search the captures in `~/wh-captures` for any frame carrying order
  `0x02` and satisfy yourself that there is none. Then write down, in
  `docs/critiques/`, what you would have to measure to settle whether the board
  persists by itself. This pairs directly with the n=1 lesson in U25. There the
  evidence was a single frame, here it is an absence, which is weaker still.

### Phase 8: Graduation

- **U28 Build a complete CLI.** In the sandbox, unaided: clap subcommands, a
  config file loaded and saved, typed errors, unit and integration tests. It
  mirrors the shape of `wh-cli` without copying it.
- **U29 Critique the reference.** Read `wh-device` and `wh-cli` properly and
  write a critique: what is well designed, what you would do differently, what
  you still do not understand. This document is the actual proof of the goal.
  Being able to write it is the thing that cannot currently be done.

## 10. Handling drift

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

## 11. Resumability

The re-entry ritual, documented at the top of `GUIDE.md`:

1. Read `PROGRESS.md` to find the current unit.
2. Run `cargo test` at the workspace root to confirm past units still pass.
3. Run `scripts/check-pointers.sh` to catch reference drift.
4. Open the current unit brief and read its Prerequisites section.

`PROGRESS.md` holds a table of unit, status, date completed, and a free text note
on where the sticking point was. The note field matters more than the status:
returning cold after three weeks, the useful information is what confused you,
not that you finished.

## 12. Known gaps and risks

1. **Phase 6 has neither an analogy nor an example.** `Rc`, `Arc` and `RefCell`
   are hidden by Go's collector and appear nowhere in `keyboard-cli`. Mitigated
   by writing worked examples directly into those three briefs, which is extra
   authoring work the other phases do not need.
2. **No async anywhere.** Not in Go's model in the same shape, not in the
   reference repo. Deliberately out of scope, see section 13.
3. **Rust Book pointers will age.** Accepted. Fix them when they break rather
   than pinning to a version that goes stale in a different way.
4. **The agent deny may not be fully expressible.** See section 6.4.
5. **Phase 7 depends on the captures surviving.** They live at `~/wh-captures`,
   outside any repository, and the README notes they are hard to replace because
   retaking them means another session at the keyboard with the vendor
   configurator open. If that directory is lost, Phase 7 loses its exercises.
6. **Motivation risk.** Thirty units with no schedule can stall. The
   mitigation is that units are small, self-contained and individually
   finishable. There is no dependency chain long enough that stalling loses
   everything.
7. **The write and persistence path is being actively refactored.** While this
   revision was written, `transport.rs` and `ops.rs` were both dirty on branch
   `phase-1`, `DeviceError::NotPersisted` had already gone from the enum, and a
   test in `ops.rs` still matched on it. U26 and U27 cite exactly that area, so
   they are the units most likely to need a pointer fix.
   `scripts/check-pointers.sh` is the mitigation, and this is the case it exists
   for.

## 13. Out of scope

1. Any change to `keyboard-cli`, of any kind, for any reason.
2. Teaching general programming. Go fluency is assumed.
3. Exhaustive coverage of the language. Macros beyond reading them, unsafe, FFI
   and async are deliberately excluded. They can be a later guide.
4. Writing new captures, or any activity requiring the physical keyboard. Phase
   7 works entirely from the existing recordings.
5. Any schedule, deadline or pace target.
6. Firmware flashing. Replacing the firmware image, bootloaders, DFU and
   recovery from a bad flash are a different subject from writing settings into
   a device that is already running its firmware. `keyboard-cli` never goes near
   it, there are no captures of it, and neither U26 nor U27 touches it.
