# Rust Learning Guide: Design

Date: 2026-08-28
Status: draft, awaiting review
Revision: 9, re-verified against keyboard-cli at 0.5.1-alpha, U00 manifest claim corrected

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
   expression. Covered in U09.
2. What `!` does. It is three unrelated things: macro invocation, boolean NOT,
   and the never type. Covered in U01.
3. What `?` does. Early return with automatic error conversion, which is the
   direct replacement for `if err != nil`. Covered in U06.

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
3. **Captures are never copied into any repository.** The durable set lives at
   `~/wh-captures` and a working copy sits in `keyboard-cli/captures`, which is
   gitignored. The durable set holds five dated session directories in three
   shapes: `.jsonl` wire captures, one HID report per line; the
   `2026-08-29-keysets` directory of `.json` whole-board state dumps; and the
   vendor's profile export strings as `.txt`. Its own README describes each
   session. Everything there carries the device serial number, so all of it is
   covered by this rule. Phase 7 reads them in place with
   `cat`, short scripts, and `jq` if it is installed. As of 2026-09-03 it is
   not, on this machine, so Phase 7's briefs should use `python3` or say to
   install `jq` first. Nothing is copied into `rust-lab`, which is a GitHub
   repository even though it is private.
4. **Claude may not write Rust in the sandbox.** Claude explains, hints, asks
   questions and reviews finished work. Iain types every line of Rust.
5. **The schedule is irregular.** There is no weekly cadence. Every unit must be
   resumable cold after an arbitrary gap, so all state lives on disk, never in a
   chat session or in Iain's head.
6. **The keyboard is never connected to, and nothing is ever written to it.**
   Every unit, including the write and persistence units U29 and U30, runs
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
  GO-TO-RUST.md           the translation table, see section 7. Not written yet.
  .claude/settings.json   the file denies
  .claude/hooks/guard.py  the three denies a permission rule cannot express
  docs/
    superpowers/specs/    this document
    critiques/            written comparisons, one per mirror exercise
  briefs/
    u00-sandbox-and-toolchain.md   the unit brief, seven sections plus a
                                   machine-readable pointer line. Claude writes
                                   these.
  units/
    u00-toolchain/        a crate Iain creates with cargo new. Claude denied.
  scripts/
    check-pointers.sh     staleness check against keyboard-cli. Not written yet.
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

One correction, measured on cargo 1.93.1 while the scaffolding was built. The
root manifest cannot be valid before the first unit crate exists. `members =
["units/*"]` is a glob and cargo refuses a glob that matches nothing, failing
with `failed to load manifest for workspace member .../units/*`. Nor does
`members = []` help: `cargo metadata` accepts it but `cargo test` then fails
with "the workspace has no members". So the re-entry ritual's second step fails
until U00 is done, and that is unavoidable rather than a mistake. It is turned
into U00's first exercise instead: run it, read the error, work out why, and
fix it by creating the crate. The reason is also written into `Cargo.toml`
itself, where somebody hitting the error will actually look.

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

### 6.4 Resolved: how the denies are actually expressed

Verified against Claude Code 2.1.236 on 2026-09-03, and now built.

**A subagent cannot be denied by name as a permission rule.** There is no
`Agent(...)` rule form in the settings schema. Rules 1 and 3 of section 6.1 are
ordinary permission rules and are in `.claude/settings.json`. Rules 2 and 4 are
not expressible that way and live in a `PreToolUse` hook,
`.claude/hooks/guard.py`, which returns `permissionDecision: "deny"`:

1. A Bash command that writes into `units/`. Prefix-wildcard rules cannot catch
   this, because a shell redirection can put the path anywhere in the command
   string. The hook matches write verbs and redirections whose target mentions
   `units/`, and deliberately leaves reads alone, since reviewing Iain's code is
   most of what the agent is for.
2. A `cargo` run inside `keyboard-cli`, in the two shapes that actually reach
   it: a `cd` into that tree followed by `cargo`, and `cargo --manifest-path`
   pointed at it. Plain `grep cargo keyboard-cli/...` stays allowed.
3. The `rust-implementer`, `algorithms-implementer` and `python-implementer`
   subagents, matched on `subagent_type`.

Two things learned building it, both worth keeping:

**The guard must fail closed.** The first version was shell and used `jq`, which
is not installed on this machine. It failed open: every single deny case
returned "allow" while looking like it worked. A guard that fails open is worse
than no guard, because it produces false confidence. It is Python now, anything
unparseable is denied, and it ships with a 21 case test covering both what must
be blocked and what must not.

**Neither mechanism is live until the settings file has been loaded, and
`/hooks` does not load it.** A session that started before
`.claude/settings.json` existed enforces nothing. Opening `/hooks` was measured
and left both the permission denies and the hook inert; only a new session
picked them up. This is the one way the whole contract can silently be absent,
so `CLAUDE.md` carries it together with a one-command probe.

All five denies were then verified live in a fresh session on 2026-09-03: the
`rust-implementer` dispatch, a Bash write into `units/`, a `cargo` run inside
`keyboard-cli`, an `Edit` under `units/`, and an `Edit` inside `keyboard-cli`.
The allow side was tested in the same pass and is intact: reads and `git log` in
`keyboard-cli`, `grep` inside `units/`, and `cargo test` at the sandbox root all
pass through. An over-blocking guard would have been a quieter failure than a
leaky one, which is why that half was tested too.

**One accepted false positive.** The Bash rules match the command string, so a
command that merely quotes a blocked command is blocked as well. Editing the
enforcement docs through a shell heredoc trips it. The fix is to edit
documentation with the file tools, not to teach the guard about quoting: a guard
that reasons about what is really a write is a guard with a hole in it.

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
2. **What trips people up.** The three or four mistakes the unit's idea
   invites, in Rust's own terms. Up to U02 this section was "Coming from Go";
   from U03 on it makes no Go comparisons at all, and neither does any other
   section Iain reads. He found the Go framing added a second language to
   translate rather than removing confusion (U03, 2026-12-13). The Go
   reasoning elsewhere in this spec remains as design rationale only.
3. **Concept.** A pointer to the Rust Book chapter, plus two or three sentences
   on what to watch for. Before a brief goes in, check every exercise,
   critique and self-check question for ideas it depends on that no earlier
   unit, and nothing in this Concept section, has taught. Each one is either
   taught here, briefly and in Rust's own terms, or flagged in the question
   itself as new, with a pointer to where it is explained. Never assume it.
   U03's critique question 3 asked why `size_of::<Fault>()` was 24 and
   depended on the enum tag (discriminant) and alignment padding, which
   nothing had covered; Iain needed several rounds of help to reach the
   answer (U03, 2026-12-13).
4. **Worked example.** A crate and symbol in `keyboard-cli` to go and read, with
   a note on what makes it a good example. Until U10 is done, never send Iain
   into a file that names `FrameError`'s variants, even to read one function:
   quote what he needs in the brief instead. `crates/wh-device/src/session.rs`
   is one such file (`roundtrip`'s body matches on a `FrameError` variant), and
   `crates/wh-device/src/replay.rs` is another (its tests call `frame::frame`
   and `frame::checksum`, showing their arguments). Check the whole file, not
   just the function a brief cites.
   A review of U08 caught this on 2026-12-15, after U02 to U04 had already
   pointed into that file.
5. **Exercise.** The mirror problem, stated as requirements. Every step that
   defines behaviour carries a small table of examples: a call, or a value
   before and after, and the result it must give. Tests are listed one row per
   test with what each asserts. Experiments are numbered steps that say what to
   record. Never a signature, body or type definition, and where choosing `&`
   or `&mut` is the lesson, the examples describe values rather than call
   syntax. Iain found one-line prose requirements as hard to pin down as the
   open self-check questions (U03, 2026-12-13). Any test that is not an
   ordinary "my code gives the right answer" test (one that checks the
   language itself, like `size_of`, or one whose real job is to compile) gets
   a short "why this test exists" note beside it: what claim it makes
   visible, and why that matters. Without one, Iain reasonably reads it as
   redundant (U03 size tests, 2026-12-13). Every example value is checked
   against a throwaway implementation outside `units/` before it goes in.
6. **Compare and critique.** Which file to diff against and what to look for.
   Output goes in `docs/critiques/`.
7. **Self-check.** Three to five questions, each anchored to a short code
   snippet with a specific thing to answer: which line fails, which error
   code, which compiles, what happens at a marked point. Never an open
   "explain X" prompt. Iain found the open form too vague to know what level of
   answer was wanted (U02, 2026-12-13). Every snippet is compiled, or its
   error reproduced, before it goes in.

## 9. Curriculum

Thirty-five units, U00 to U33 plus U05b, across nine phases. Every pointer
below was re-verified against `keyboard-cli` on 2026-08-30 after roughly 160 commits, and
again on 2026-09-06 after roughly 190 more, with that repo at 0.5.0-alpha on
branch `phase-3-socd`. The second pass broke no pointer at all. One description
drifted: the `rt_records` doc comment U29 praised at length has since been cut
down, and U29 now says so. The pass also picked up new material worth citing:
`docs/protocol.md` (U10, U24), `wh_cli::confirm` (U15) and `wh_proto::socd`
(U16, U17).

A third pass on 2026-12-07, with that repo at 0.5.1-alpha on `main` after 144
more commits, again broke no pointer. Two counts drifted: the workspace now has
five crates, since `wh-tui` was added, and `wh_device::ops` has sixteen
`<T: Transport>` functions rather than roughly ten. The same pass also found an
error in the guide itself. U00 claimed a manifest proves a crate does no I/O.
It cannot, because the standard library brings file and network access with no
dependency line. U00 and U14 now say what a manifest does and does not prove.

The shape follows from section 2 and from one rule: no unit may need a concept a
later unit teaches. Ownership comes first, being the one large idea Go does not
have. Errors come second, ahead of lifetimes, because nearly every signature
worth reading returns a `Result`. Lifetimes come third, when the rest of a
signature is finally readable. Modules and tests come fourth, because privacy is
what Phase 5 is built on. Traits and generics come fifth, and stay short because
Go interfaces transfer. Phase 6 is the material with neither a Go analogy nor an
example in the reference repo. Phase 7 is the hardware and Phase 8 is the proof.

Four of those orderings are load-bearing rather than a matter of taste. They were
wrong in an earlier revision, so they are written down:

1. `Option` and `Result` (U05) precede the flagship lifetime exercise (U10),
   whose signature is `parse(report: &[u8]) -> Result<Reply<'_>, FrameError>`
   and which cannot be attempted without them.
2. `Box` (U03) precedes the boxed error source in U08 and `Box<dyn Trait>` in
   U18.
3. Module privacy (U13) precedes newtypes with private fields (U16). A type
   cannot protect an invariant it cannot hide, and U16's exercise is to attack
   your own type from outside its module.
4. Tests (U15) precede traits as a testing seam (U19), which is a unit about
   test design that happens to use a trait.

One ordering is a deliberate cost rather than a win. Putting errors before the
flagship means `frame::FrameError` would be read fifteen lines above the function
U10 asks you to write blind, so U07 uses `SelectError` instead and `FrameError`
waits until U15. Phase 3 still shows one line of `frame::checksum`, in U09,
because the pattern trap in it is worth more taught than discovered.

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

### Phase 1: Ownership, moves and references

The one large idea Go does not have, and the split that follows from it. Go's
collector makes ownership invisible, and Go has one pointer type where Rust has
two.

- **U02 Ownership, moves and Copy.** Worked example: `wh_proto::value::Um`, a
  `Copy` newtype over `u16` whose `to_mm(self)` takes self by value. Note its
  field is `pub`, so anyone can write `Um(9999)`. U16 comes back to this and
  shows the same shape with the field closed.
- **U03 Box and the heap.** A `Box` is an owning pointer. One owner, the value
  on the heap, freed when the box goes out of scope.
  Coming from Go: this is `type Node struct { next *Node }`. A type that contains
  itself has no fixed size, so the inner one has to sit behind a pointer. Rust
  says the same thing and adds who owns it.
  Worked example: `DeviceError::Batch` in `wh_device::transport`, whose `source`
  field is a `Box<DeviceError>` for exactly that reason. Read it for the shape
  only. Why that error carries a `source` at all, and what `#[from]` does with
  it, is U08.
- **U04 `&T` versus `&mut T`.** The split Go does not have. Many shared readers,
  or one exclusive writer, never both. Worked example:
  `Session::roundtrip(&mut self, req: &[u8; 64])` in `wh_device::session`, where
  both kinds appear in one signature and each is the right choice. Read the
  parameters only. What that function returns is Phase 2's business.

### Phase 2: Errors

Go transfers well here, so this phase teaches the ergonomics rather than the
concept. It comes before lifetimes because nearly every function worth reading
in `keyboard-cli` returns a `Result`, including every function in the flagship
exercise. Learning lifetimes from code whose signatures you cannot yet read
costs more than it saves.

- **U05 Option and Result.** Against Go's `(T, error)` and zero values. The new
  idea is that absence is a type, not a nil. Worked examples:
  `keys::usage_for_name` and `value::Um::from_mm`.
- **U05b Closures and iterators.** Added on 2026-12-16, when Iain noticed that
  every brief so far had deferred closures to "a later unit" and no unit taught
  them. Real error-handling code is full of `.map_err(|e| ...)` and
  `.ok_or_else(|| ...)`, and `keyboard-cli` reads lists with iterator chains
  everywhere, so it sits after U05 and before `?`. Captures are U04's borrow
  rules again, which is why it can come this early. The `Fn` traits as bounds
  on generic functions stay in U18. Lettered rather than renumbered, so no
  later unit number changes. Worked examples: `in_universe` and `retain` in
  `Selector::resolve`, `keys::suggestions`, and the `.and_then` and
  `.ok_or_else` chains in `wh_config::store`.
- **U06 The `?` operator.** Directly answers the day one question. `?` is
  `if err != nil { return err }` plus an automatic type conversion, in one
  character. Teach that the conversion is a real `From` call, not magic, because
  that is what makes U08 comprehensible.
- **U07 Error enums with thiserror.** Worked example:
  `wh_proto::select::SelectError`, seven variants, every message written for
  somebody who has just mistyped a `--keys` flag. `Unknown(String, String)`
  carries a suggestion alongside the bad input, and `AmbiguousWithGroup` spends
  four lines naming the two commands that would resolve it. Second example:
  `wh_proto::value::ValueError`, whose `OutOfRange(f64, f64, f64)` carries the
  value and both bounds so the message can state all three. Go would reach for
  `fmt.Errorf` and lose the structure: the text would read the same, but nothing
  could match on it.
  Deliberately not used here: `frame::FrameError`. It sits fifteen lines above
  the function you implement blind in U10, so opening that file now would spoil
  the flagship. It is read in U15, once the exercise is done.
- **U08 Layering errors across crates.** Worked example:
  `DeviceError::Frame(#[from] wh_proto::frame::FrameError)`, which is what makes
  `?` convert a `FrameError` into a `DeviceError` with no code. Then the `Batch`
  variant, which carries how many frames already reached the device, and
  `KeysetKindMismatch { expected, found }`, which names both sides of the
  mismatch rather than saying only that one happened. Those are unusually good
  error design and make a strong critique target: the error tells the user what
  state their hardware is actually in.

### Phase 3: Lifetimes and borrowed data

Go gives a head start on the syntax and none at all on the rules. This is where
the borrow checker starts rejecting programs. It follows errors so that by now
the only unfamiliar thing left in a signature is the lifetime itself.

- **U09 `&` and `*` in expressions versus patterns.** Directly answers the day
  one question. In an expression `&` adds a reference and `*` removes one. In a
  pattern the meanings invert: `&` destructures a reference away. Worked example:
  `if let Some(&last) = payload.last()` in `wh_proto::frame::checksum`, where
  `payload.last()` yields `Option<&u8>` and the pattern binds `last` as a plain
  `u8`. This trips up almost everyone and it is in the very first function of the
  flagship exercise, so it is taught immediately before it.
- **U10 Borrowing from an input buffer, and lifetimes.** The flagship mirror
  exercise. Worked example, opened at step 3 of the mirror loop and not before:
  `wh_proto::frame`, specifically `Reply<'a> { payload: &'a [u8] }` and
  `parse(report: &[u8]) -> Result<Reply<'_>, FrameError>`. The whole phase has
  been arranged to keep that file shut until you have written your own version,
  so do not spend the effort and then read it early.
  The requirements to implement from now exist as prose: the Framing, Checksum
  and Replies sections of `docs/protocol.md` in `keyboard-cli`, written up from
  the captures on 2026-09-05. Reading those sections is not just allowed but the
  intended starting point. They describe the wire format, not the Rust, so the
  exercise survives contact with them. `frame.rs` itself stays shut.
  Exercise: implement checksum, frame and parse from the protocol requirements
  alone. It is a pure function over bytes with no I/O, it is fully testable, and
  the lifetime exists for a real reason rather than as an exercise. In Go this
  would be a `[]byte` sub-slice and the collector would handle the rest, so the
  lifetime annotation is exactly the delta being taught.
- **U11 Owned versus borrowed returns.** Worked example: the contrast pair in
  `wh_proto::keys`, where `builtin_group` returns an owned `Option<Vec<u8>>` and
  `name_for_usage` returns a borrowed `Option<&'static str>`. Same file, same
  shape, different ownership decision, with a real reason for each. In Go both
  would be a slice and a string and the distinction would not exist.
  This follows the flagship on purpose. `Option<&'static str>` is only readable
  once you know what a lifetime is, and the decision it encodes is only
  interesting once you have had to make one yourself.
- **U12 Static strings and borrowed structs.** Worked examples:
  `wh_proto::keys::TABLE` as a `&[(&str, u8)]` const table, and the local
  `struct Cfg<'a> { groups: &'a HashMap<String, Vec<u8>> }` inside
  `wh_config::store`, which borrows the data it is about to write out rather
  than cloning it.

### Phase 4: Modules, crates and tests

Small, and placed here rather than later for two reasons. Privacy is the
mechanism the whole of Phase 5 rests on, since a type cannot protect an
invariant it cannot hide. And the flagship is now behind you, so the tests worth
studying are tests for code you have already written a version of yourself.

- **U13 Modules and visibility.** Against Go packages and capitalised exports.
  Worked example: the nested `pub mod cmd`, `pub mod layout` and `pub mod order`
  inside `wh_proto::cmds`.
- **U14 Workspaces and crate boundaries.** Revisits, rather than introduces, the
  observation U00 made from the manifests: `wh-proto` has one dependency, and
  its code does no I/O at all. U00 noticed it. This unit is where the reasoning
  is earned, because by now Iain has written code that had to sit on one side of
  that line. Worked example: the five crate split, and specifically what would
  have to change to put a single file read inside `wh-proto`. The honest answer
  is that nothing in its `Cargo.toml` would, because `std::fs` needs no
  dependency. The manifest enforces the third-party half of the boundary and
  only discipline enforces the rest. That decision is what makes the replay
  testing in U19 possible.
- **U15 Tests, and what a good test is.** Worked examples: `#[cfg(test)] mod
  tests` inside `frame.rs`, which is a Go programmer's first surprise since tests
  live in the same file rather than a `_test.go` sibling, against the integration
  test at `crates/wh-cli/tests/dump.rs`. Read
  `frame::tests::checksum_pins_last_payload_byte_term` closely. It exists
  specifically so that deleting a term from the checksum would fail the suite.
  That is the difference between a test and a test that catches something.
  You wrote a version of `frame.rs` yourself in U10, so this is a comparison
  rather than an introduction. Read its `FrameError` too, held back from U07 for
  exactly this moment, and ask why it has a variant yours does not.
  Second worked example: the table-driven test in `wh_cli::confirm`, which
  guards whole-board destructive writes behind a typed `yes`. Its test walks the
  exact input set the operator ruled on, `yes` in every capitalisation passing
  and every prefix or extension failing, so a rewrite that accepted `y` fails on
  the specific input it got wrong rather than on a single representative case.
  That is a test for a decision, not for an implementation.

### Phase 5: Types, traits and generics

Go interfaces transfer almost directly, so the trait units are shorter than they
would otherwise be. The deltas are explicitness, dispatch, and the fact that a
derive generates a real trait impl subject to the same rules as a hand-written
one. The phase opens on type design rather than traits, because a newtype with a
private field is the smallest useful thing an `impl` block is for.

- **U16 Newtypes and the invariant boundary.** A struct with a private field and
  a constructor returning `Result` is a wall. On the far side of it the value is
  known good, and no other code ever needs to check again. Parse once, do not
  validate everywhere.
  Worked example one: `wh_proto::cmds::ProfileNumber(u8)`. The field is private
  and there are two constructors, `from_wire_index` for the wire's zero-based
  index and `from_one_based` for a stored one-based number, each with its own
  error variant so the message can name which convention was broken. The
  off-by-one between what the UI shows and what the wire carries stops being a
  bug that can happen.
  Worked example two: `wh_device::keyset::Membership` and `KeysetIndex`. Both
  have private fields, and both carry the layout they belong to, so a caller
  cannot pair one layout's entries with the other layout's kind. Their doc
  comments say plainly that the only way to build one is `read_membership` or
  `next_index`. Read `KeysetIndex::restoring` too: it is a deliberate escape
  hatch for `wh restore`, and it is documented with the reason it has to exist.
  That is what a justified hole in a wall looks like.
  Worked example three, the strongest of the set: `wh_proto::socd::Pairing`, two
  keys and a winner, private fields, and a constructor that rejects a pair of
  the same key or a winner outside the pair (`PairError`). Its module doc says
  why the type exists at all: the board rewrites replies per queried key, so one
  setting has two spellings on the wire, and only a model with no raw wire byte
  in it can compare them. The invariant is not guarding against bad input so
  much as erasing a representation difference the hardware itself creates.
  Coming from Go: the instinct is familiar, since Go has unexported fields and
  defined types. It breaks in one place, and the break is the point. Go always
  gives you the zero value, so `ProfileNumber{}` or `var p ProfileNumber` is
  always reachable and the invariant holds only by everyone's good behaviour. A
  Rust type with a private field and no `Default` cannot be built at all except
  through your constructor, so "every value of this type is valid" is a
  guarantee rather than a convention.
  Exercise: define a type wrapping a number with a range invariant. Private
  field, constructor returning `Result`, accessors. Then, from outside the
  module, try to construct an invalid one and satisfy yourself that you cannot.
  Self-check: why does `ProfileNumber` need two constructors and two separate
  error variants rather than one of each?
- **U17 Traits versus Go interfaces.** The concept is familiar. The delta is that
  `impl Trait for Type` must be written out, nothing is inferred. Also covers the
  derive traits, which Go has no equivalent of. Worked examples:
  `pub trait Transport` in `wh_device::transport`, and the derive list on `Um`,
  which is `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord`.
  One more thing a derive cannot do: be wrong on purpose.
  `wh_proto::socd::Pairing` implements `PartialEq` by hand, ordering the two
  keys before comparing, because a pairing is unordered and the derived
  field-by-field equality would call the same setting two different things
  depending on which order the keys arrived in. Deriving is the default; this is
  what earning an exception looks like. Compare with Go, where `==` on a struct
  is always field-by-field and the alternative is an `.Equal` method nobody is
  forced to call.
- **U18 Generics versus dyn.** In Go every interface value is dynamically
  dispatched. In Rust the default is generics, monomorphised at compile time,
  and `dyn Trait` is the opt-in Go-shaped alternative. Worked examples:
  `Session<T: Transport>` and the sixteen or so `<T: Transport>` functions in
  `wh_device::ops`, against `impl Transport for Box<dyn Transport>`. That impl
  carries a doc comment explaining exactly why both exist in one codebase, which
  is rare and worth reading closely. Also owed from U05b: the `Fn`, `FnMut`
  and `FnOnce` traits as bounds on functions that take closures, and
  `impl Trait` in return position, which U05b used in one shape
  (`-> impl Fn(u32) -> u32`) without explaining.
- **U19 Traits as a testing seam.** Worked examples: `ReplayTransport` in
  `wh_device::replay` and `FlakyTransport` in the `wh_device::session` tests.
  This is the same pattern as accepting an interface in Go to fake it in tests,
  so the idea lands immediately. The point of the unit is seeing it done well:
  the whole protocol stack is tested with no keyboard plugged in.
  Second worked example, the same idea in a different disguise:
  `wh_cli::picker` splits a pure `PickerState`, which is selection state plus a
  key code in and an outcome out, from the `ratatui` and `crossterm` calls that
  draw it. The interesting half is unit tested with no terminal attached, for
  the same reason the protocol stack is tested with no keyboard attached.
- **U20 Serde, derive macros and the orphan rule.** `#[derive(Serialize,
  Deserialize)]` writes trait impls for you at compile time, which is why this
  sits in the traits phase: it is traits, generated.
  Coming from Go: `encoding/json` and struct tags transfer almost directly.
  `#[serde(default)]` covers what a missing field should become on read, and
  `skip_serializing_if` covers what to leave out on write. The genuinely new part
  is the orphan rule.
  The orphan rule: you may implement a trait for a type only if you own the trait
  or you own the type. `wh-config` owns neither serde's traits nor `wh-proto`'s
  `ProfileNumber`, so it cannot write that impl at all. Go has a comparable rule,
  in that you cannot define a method on another package's type, but Go never
  meets the problem because `encoding/json` reflects at run time instead of
  generating code.
  Worked example: `wh_config::profile`, a module that exists solely to get round
  this. Its module doc states the whole problem in six lines, and
  `#[serde(with = "crate::profile")]` on `Snapshot::profile` points the derive at
  it. The bridge goes through `ProfileNumber`'s public constructors only, so a
  hand-edited snapshot claiming `profile = 0` is rejected on load by exactly the
  invariant a live device reply is held to. That is U16's wall still standing at
  the file boundary.
  Also read the `#[serde(default)]` on `KeyToml`'s keyset fields, which is what
  lets snapshots written before those fields existed still load today. Format
  evolution is most of what serialisation work actually is.
  Exercise: give a type JSON serialisation, write a file with it, then add a
  field and make the old file still load.
  Self-check: why can `wh-config` not simply write `impl Serialize for
  ProfileNumber`, and what are the three ways round it?

### Phase 6: No Go intuition and no worked example

Expanded from the original plan. These concepts are hidden by Go's collector and
runtime, and `keyboard-cli` uses none of them, so this phase has neither an
analogy nor an example to lean on. It gets more support, not less: worked
examples must be written into the briefs themselves.

- **U21 Shared ownership: Rc and Arc.** Why a garbage collector's job becomes a
  type when there is no collector.
- **U22 Interior mutability: Cell and RefCell.** Mutation through a shared
  reference. The two types do it differently. `Cell` never hands out a
  reference to what it holds: it copies or swaps the whole value in and out, so
  there is nothing for the borrow rules to check. `RefCell` does hand out
  references, and it is the one where the borrow rules move from compile time
  to run time, panicking on a second mutable borrow instead of refusing to
  compile.
- **U23 Concurrency: threads, Send and Sync.** Against goroutines and channels.
  Included because Go fluency guarantees this question gets asked, and because
  `Send` and `Sync` are the payoff for everything in Phases 1 and 3, ownership
  and lifetimes. Optional in
  the sense that it can be deferred, not skipped.

### Phase 7: How the bytes reach the hardware

The most motivating material available, because it is the reason the repository
exists. It is also a distinct skill from learning Rust: this phase teaches
protocol reverse engineering, using Rust as the tool. It sits before graduation
because U33 critiques `wh-device`, which is the hardware layer, and that critique
would be hollow without it.

No unit in this phase requires the keyboard, or a build of `keyboard-cli`. Every
exercise runs against the recorded captures, and nothing in this phase ever sends
a byte to real hardware. See hard constraint 6. This matters most in U29 and U30,
which are about writing: the point is to understand the write path completely
while never once performing a write on the device.

- **U24 How a keyboard talks: USB, HID and reports.** Report descriptors, usage
  pages, and why a vendor puts its configuration channel on a private usage page
  rather than the standard keyboard one. Worked example: `wh_device::hid`,
  specifically `IDS` as the (vendor id, product id) pairs, `USAGE_PAGE` of
  `0xFFA0` and `USAGE` of `0x01`. That page number is in the vendor-defined
  range, which is exactly why the configurator can talk to the board without the
  operating system treating the traffic as keystrokes.
  The protocol above that channel is now written up in `docs/protocol.md` in
  `keyboard-cli`: framing, the command table, layout ids, and each measured
  feature. It is the map for this whole phase. Skip its Framing, Checksum and
  Replies sections until U10 is done if reading this early, and note the two
  sections that spell out what is still unknown, `Open items` and the firmware
  pin. A protocol document that lists its own open questions is the standard
  Phase 7 asks capture write-ups to meet.
- **U25 The two things called a shim.** They are unrelated and the shared name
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
- **U26 Capture and diff methodology.** The transferable skill, and it applies
  to a mouse, a headset or anything else with a vendor configurator. Five steps:
  find the vendor's own software, get between it and the device, drive one single
  variable per capture, diff the captures to locate meaning, then prove the codec
  against the recording. Worked example: `capture/README.md`, which is emphatic
  about the one-variable rule and explains why.
  Exercise: diff `rt-on-w-0.5.jsonl` against `rt-off-w.jsonl` in
  `~/wh-captures/2026-08-28` and locate, unaided, the byte that carries the
  travel distance. No Rust required, and it is the single best demonstration of
  why step three matters.
- **U27 State diffing, the other way to find out.** U26 diffs the wire. This unit
  diffs the state. When one click in the vendor UI produces hundreds of frames,
  reading the device's own settings before and after is often faster and always
  clearer than decoding the traffic, and the two methods check each other.
  Worked example: `~/wh-captures/2026-08-29-keysets`, nine `wh dump` JSON
  snapshots taken between vendor actions, running baseline, create, create,
  create, delete, create, custom value, restore. One change per step, the same
  single-variable discipline U26 insists on, applied to state instead of bytes.
  Each dump is all 68 keys with their actuation point, mode and keyset
  membership, so a plain diff of two files shows what a keyset is without a
  single frame being decoded.
  Worked example two: `docs/keysets.md` in `keyboard-cli`, as a model of how to
  write findings up. Its opening says everything in it is measured and that
  anything inferred is labelled as such. It states allocation as max plus one,
  monotonic, never reusing a gap, then gives the table of five measurements
  across both layouts that supports it. Read what it declines to claim as
  closely as what it claims.
  Exercise: diff `dump-05-delete-ap-1.json` against `dump-06-create-ap-3.json`
  and work out the allocation rule unaided, in particular what happens to the
  index that was just deleted. Then check yourself against `docs/keysets.md` and
  write the comparison into `docs/critiques/`.
  These dumps carry the device serial exactly as the wire captures do, so hard
  constraint 3 applies to them unchanged: read them where they are, copy nothing.
- **U28 Golden testing against real traffic.** Worked example:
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
- **U29 The write path: from a flag to bytes on the wire.** Reading is safe and
  writing is not, so this unit follows one settings change all the way down.
  Trace `wh set rt --keys w --set 0.5` from `wh_cli::run` into
  `wh_device::ops::rt_records`, into `wh_proto::cmds::write_key_records`, into
  `Session::roundtrip_many`, and out through `Transport::send`. Three things to
  take from it, all of them Rust design decisions rather than protocol facts:
  1. **Read before write.** `rt_records` reads each key's current MODE so that
     a sensitivity-only change preserves the `RtContinuous` variant instead of
     silently collapsing it. Writing a whole value when you only own part of it
     is silent data loss, and it happens on every tweak until someone notices.
     The doc comment once argued this at length and has since been cut to four
     lines in a comment diet, which is itself worth a thought at critique time:
     the behaviour is now pinned by tests rather than prose, and the exact
     command this unit traces appears verbatim in a clap parse test in
     `wh_cli::cli`.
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
- **U30 Does it survive a power cycle?** The persistence question, and the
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
     `DeviceError::NotPersisted` was an earlier attempt at that report. It has
     since been removed from the tree entirely, so read it with
     `git log -S NotPersisted` rather than expecting to find it on disk. The
     decision is the lesson, not the variant.
  4. **On another device.** A mouse or a headset changes the usage page, the
     report length and the command bytes. It changes none of the above. You still
     cannot tell applied from saved without measuring it, and you still cannot
     make a multi frame write atomic.
  Exercise: search the captures in `~/wh-captures` for any frame carrying order
  `0x02` and satisfy yourself that there is none. Then write down, in
  `docs/critiques/`, what you would have to measure to settle whether the board
  persists by itself. This pairs directly with the n=1 lesson in U28. There the
  evidence was a single frame, here it is an absence, which is weaker still.

### Phase 8: Graduation

- **U31 Build a complete CLI.** In the sandbox, unaided: clap subcommands, a
  config file loaded and saved, typed errors, unit and integration tests. It
  mirrors the shape of `wh-cli` without copying it.
- **U32 Shipping it.** Getting a Rust binary to somebody else. No new language
  content, which is why it sits here and not earlier.
  1. **Cross compilation.** The keyboard is on the Windows host and WSL cannot
     see USB, so the binary is built for `x86_64-pc-windows-gnu`.
     `.cargo/config.toml` is two lines naming the mingw-w64 linker. U25 showed
     the `bin/wh` shim that runs the resulting exe; this is the half that
     produces it.
  2. **Packaging.** `scripts/package-release.sh` builds the archive that actually
     reaches a recipient, and `dist/` holds the result. Read its header comment
     on why the version is parsed with `sed -n ... p` rather than a bare `s///`:
     a non-matching line would otherwise pass through unchanged and end up in the
     archive's filename.
  3. **Licence obligations.** Distributing a binary distributes every dependency
     compiled into it. `LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.md` and
     `THIRD_PARTY_NOTICES.md` exist for that, and the third-party file is
     explicit that it covers two separate things: the crates.io graph, and the
     Rust standard library and mingw-w64 runtimes that the linker adds beyond
     that graph. An earlier draft covered only the first and was wrong. Go
     programmers meet this too and usually ignore it until somebody asks.
  Exercise: package the CLI from U31. A release build, an archive, and a
  third-party notices file generated from your own dependency tree rather than
  written by hand.
- **U33 Critique the reference.** Read `wh-device` and `wh-cli` properly and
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

Two days later the estimate looks conservative. By 2026-08-30 the repo had taken
roughly 160 further commits, sat on branch `phase-2-keysets` with two agent
worktree branches alongside it, gained a whole keyset device layer, moved its
storage from TOML to JSON, acquired a `ratatui` picker, relicensed to Apache-2.0
and shipped a packaged Windows binary. Exactly one cited symbol broke in all of
that, `DeviceError::NotPersisted`, and it broke in the way U30 had already
predicted. Citing by crate and symbol is doing its job.

Drift is also an asset, not only a cost. While the guide runs, `keyboard-cli`
keeps receiving agent-written Rust. Once Iain reaches Phase 4, a recent diff from
that repo becomes a live review exercise with no authoring effort. That is no
longer theoretical: the keyset work alone is a large, self-contained, well
documented diff sitting there waiting to be reviewed.

The second verification pass, 2026-09-06, gives a cleaner read on the drift
rate. Roughly 190 further commits landed in three days: a complete SOCD feature
mirroring the three-crate split, a typed confirmation guard for whole-board
writes, `wh set ap --base`, `wh set mm`, restore refusals, a 2026-09-05 capture
sitting, and four more shipped versions, ending at 0.5.0-alpha. Zero cited
symbols broke. The one drift was descriptive, a doc comment U29 praised for its
length being cut short in a comment diet. Citing by crate and symbol continues
to hold; citing prose qualities like "argues at length" is what ages.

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
6. **Motivation risk.** Thirty-five units with no schedule can stall. The
   mitigation is that units are small, self-contained and individually
   finishable. There is no dependency chain long enough that stalling loses
   everything.
7. **The write path refactor happened, and cost one pointer.** Recorded here
   because it is the only measured data point on how badly drift actually bites.
   `DeviceError::NotPersisted` was mid-removal when U29 and U30 were written and
   is now gone from the tree entirely. Those two units survive because they cite
   it as a decision to read in `git log`, not as a symbol expected on disk.
   Nothing else broke across roughly 160 commits.
8. **Several units depend on code younger than the guide.** U15, U16, U17, U20,
   U27 and U32 cite the keyset layer, the SOCD module, the confirm guard, the
   serde bridge, the keyset dumps and the release script, none of which has
   reached a stable release. They are the likeliest to drift next.
   `scripts/check-pointers.sh` is still the mitigation, with one requirement
   learned on 2026-09-06: a pointer that names a file must be checked as a path
   on disk, not grepped for as content. The grep form reported the release
   script missing while it sat exactly where it always was, a false alarm this
   time, and the same bug would report a deleted brief target as present if its
   name appeared in prose somewhere.
9. **The capture backup convention slips unless something re-checks it.** Found
   on 2026-09-06: forty-seven captures from three later sittings existed only in
   the gitignored working copy, where a deleted checkout would have lost them
   with nothing noticing. Backfilled to `~/wh-captures` the same day,
   checksum-verified, so the durable set is whole again and Phase 7 may cite any
   of the five session directories. The standing rule, now also in that
   directory's README: every new sitting gets copied into a new dated directory
   there, and nothing in the durable set is ever overwritten. The re-entry
   ritual is the natural place to notice a gap, since it already compares the
   two worlds.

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
   it, there are no captures of it, and neither U29 nor U30 touches it.
7. Writing a TUI. `wh_cli::picker` is read in U19 for how it separates pure state
   from terminal I/O, not as an invitation to learn `ratatui`.
8. Licence and compliance work as a subject. U32 covers what shipping a binary
   obliges you to include, because that is part of shipping. Choosing a licence,
   or auditing one, is not part of learning Rust.
