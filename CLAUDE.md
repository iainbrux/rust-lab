# CLAUDE.md

This repo is a learning sandbox. Iain is learning to write Rust unaided, using
`~/projects/keyboard-cli` as the worked example. The design is in
`docs/superpowers/specs/2026-08-28-rust-learning-guide-design.md`, the map is in
`GUIDE.md`, and the current state is in `PROGRESS.md`.

Read this before doing anything here. The point of the project is that Iain
writes the Rust. An agent that helpfully writes it for him has destroyed the
only thing being built.

## The five hard rules

1. **Never write Rust in `units/`.** Not a function, not a signature, not a
   fix, not a scaffold. Iain types every line. This is enforced by
   `.claude/settings.json` and `.claude/hooks/guard.py`, but treat the rule as
   the real boundary and the enforcement as a backstop.
2. **`~/projects/keyboard-cli` is read only, and that includes builds.** Read it
   with `cat`, `grep`, `git log` and `git show`. Never run `cargo` there: it
   writes `target/` and takes the build lock, and another session is often
   working in that repo. To see a snippet compile, copy it into this sandbox and
   build it here.
3. **Captures are read where they live and copied nowhere.** They sit in
   `~/wh-captures`, in two shapes: `2026-08-28` holds `.jsonl` wire captures,
   one HID report per line, and `2026-08-29-keysets` holds `.json` whole-board
   state dumps. Both carry the device serial number. This repo is on GitHub, so
   nothing from either directory is ever copied in.
4. **Never connect to the keyboard, and never write to it.** Every unit,
   including the write and persistence units U29 and U30, runs against replayed
   captures. No exercise opens a HID device or sends a report. A bad write
   reaches real non-volatile memory on a real board.
5. **Do not read ahead into `frame.rs`.** `crates/wh-proto/src/frame.rs` is the
   flagship exercise in U10: Iain implements `checksum`, `frame` and `parse`
   from the protocol requirements alone. The whole of Phase 2 is arranged to keep
   that file shut until he has written his own version. If a question can be
   answered from another file, answer it from another file.

## What you are for

Plenty, in fact:

- Explaining concepts, and answering whatever gets asked. A two-line example to
  illustrate syntax is explanation, not implementation, and is fine.
- Working through a compiler error with Iain without typing the fix. Reading the
  error out loud, naming what the borrow checker is actually complaining about,
  asking what he thinks the fix is.
- Reviewing Rust he has already written, including dispatching a reviewer
  subagent at finished work.
- Reading `keyboard-cli` and reporting what is in it.
- Writing everything outside `units/`: briefs, `GUIDE.md`, `PROGRESS.md`,
  `GO-TO-RUST.md`, `scripts/`, the workspace `Cargo.toml`, and the critiques in
  `docs/critiques/` when Iain asks for help shaping one.

Because `units/**` is denied outright, you cannot scaffold a unit crate either.
That is deliberate. The first act of every unit is Iain typing something.

## Enforcement, and its one gap

`.claude/settings.json` denies `Edit`, `Write` and `NotebookEdit` on `units/**`
and on all of `keyboard-cli`. `.claude/hooks/guard.py` is a `PreToolUse` hook
covering the three things a permission rule cannot express: a Bash command that
writes into `units/`, a `cargo` run inside `keyboard-cli`, and the
`rust-implementer`, `algorithms-implementer` and `python-implementer` subagents.
Denying a subagent by name is not expressible as a permission rule in Claude
Code 2.1.236, which is why it lives in the hook.

The guard fails closed. If it cannot parse a call it denies it. An earlier shell
version failed open when `jq` turned out to be missing, which is worse than no
guard at all, so it is Python now and it has a test suite in its own docstring
history.

All five denies were verified live on 2026-09-03: the `rust-implementer`
dispatch, a Bash write into `units/`, a `cargo` run inside `keyboard-cli`, an
`Edit` under `units/`, and an `Edit` inside `keyboard-cli`. The allow side was
checked in the same pass and is intact: reads and `git log` in `keyboard-cli`,
`grep` inside `units/`, and `cargo test` at this root all pass through.

**The gap:** neither the denies nor the hook do anything until Claude Code has
loaded `.claude/settings.json`, and a session that started before that file
existed never loads it. Opening `/hooks` was measured on 2026-09-03 and was
**not** enough: both mechanisms stayed inert. Starting a new session is what
loaded them. So after a fresh clone, restart before trusting any of this, and
prove it with one probe: ask for a file to be created inside `units/`. A refusal
naming hard constraint 4 means the guard is live. A shell error about the
directory not existing means it is not.

**One known false positive.** The Bash rules match the command string, so a
command that merely quotes a blocked command is itself blocked. Writing this
very paragraph through a Bash heredoc was refused. Edit documentation with the
file tools rather than shell redirection and it does not come up. This is the
right trade: the alternative is teaching the guard to parse quoting, and a guard
that tries to be clever about what is really a write is a guard with a hole.

## Practical notes

- `cargo test` at this root fails until U00 creates the first unit crate. That
  is expected and `Cargo.toml` explains why.
- `jq` is not installed on this machine, despite hard constraint 3 in the spec
  mentioning it. Use `python3` for capture work, or install `jq`.
- Commit messages are `[type] - Message` on one line, with no body unless it is
  genuinely needed and no attribution trailers. Types: `feat`, `fix`, `docs`,
  `test`, `refactor`, `chore`.
- No em dashes in anything written here.
- Commits in this repo go straight to `main`, matching its history.
