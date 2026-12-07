# U00 Sandbox and toolchain

<!-- pointers: wh-proto, wh-device, wh-config, wh-cli, wh-tui, edition.workspace, cfg(windows), hidapi, thiserror -->

Phase 0. The aim is a working sandbox and a feel for the shape of a Cargo
workspace. No Rust language content, and no reading of any `.rs` file.

## 1. Prerequisites

None. This is the first unit.

## 2. Coming from Go

The tooling maps over almost one for one:

| Go | Rust | Note |
|---|---|---|
| `go.mod` | `Cargo.toml` | Same job, per package rather than per module |
| `go.sum` | `Cargo.lock` | One per workspace, not one per crate |
| `go build ./...` | `cargo build` | |
| `go test ./...` | `cargo test` | |
| `go vet` | `cargo clippy` | Clippy is far more opinionated than vet |
| `gofmt` | `cargo fmt` | Both non-negotiable. `cargo fmt` can be configured with a `rustfmt.toml`, but most projects, `keyboard-cli` included, keep the defaults |

The one thing that does not map is the unit of organisation. In Go a package is
a directory inside a module, and a module is the thing with a `go.mod`. Rust
has three words where Go has two:

- A **crate** is the compilation unit: one library, or one binary.
- A **package** is the thing with a `Cargo.toml`. It holds at most one library
  crate and any number of binary crates. Most packages hold exactly one crate,
  which is why people say "crate" for both.
- A **workspace** is a set of packages that share one `Cargo.lock` and one
  `target/`.

So `keyboard-cli` having five `Cargo.toml` files under `crates/` is not five Go
modules. It is closer to one Go module with five packages, except each one
compiles separately and declares its own dependencies.

That last part is the interesting bit, and it is what the worked example is for.

## 3. Concept

The Rust Programming Language, the "Getting Started" chapter for `cargo new`,
`cargo build` and `cargo run`, and the "Cargo Workspaces" section of the
"More about Cargo" chapter. Chapter numbers drift between editions, so go by
title.

What to watch for: a crate declaring its own dependencies means you can tell
which outside libraries it can reach by reading eight lines of TOML. That is a
design tool, not just bookkeeping, and section 4 is one repo using it
deliberately.

Be precise about what the manifest cannot tell you. The standard library comes
with every crate and needs no dependency line, and it includes file access
(`std::fs`), networking (`std::net`) and threads. So a manifest rules out
third-party capabilities, such as talking to USB through `hidapi`, but it says
nothing about whether the code opens a file. Only reading the code tells you
that.

## 4. Worked example

Read four files in `~/projects/keyboard-cli`. Read only the manifests. Open no
`.rs` file in this unit, and remember rule 2 in `CLAUDE.md`: never run `cargo`
in that directory.

    Cargo.toml                  the workspace root
    crates/wh-proto/Cargo.toml
    crates/wh-device/Cargo.toml
    crates/wh-cli/Cargo.toml

Four things worth noticing, in order of how much they will pay off later:

1. **`wh-proto` has exactly one real dependency, `thiserror`.** No serde and no
   hidapi, so it cannot serialise anything or touch USB. `serde_json` appears
   only under `[dev-dependencies]`, so tests can use it and the shipped crate
   cannot. The crate also does no file or other I/O, but that is a choice
   visible only in its code, not something the manifest enforces (see section
   3). Together those decisions are what make the entire protocol stack
   testable with no keyboard attached, which you will see for yourself in U19.
2. **`wh-device` declares `hidapi` under
   `[target.'cfg(windows)'.dependencies]`.** A dependency that only exists on
   one platform. The keyboard is on the Windows host and WSL cannot see USB, so
   the crate is built for Windows when it needs to talk to hardware. U25 covers
   the rest of that story.
3. **`edition.workspace = true` and `publish = false`.** The first inherits a
   value from the workspace root so it is stated once. The second is a guard
   against an accidental `cargo publish`.
4. **`wh-proto` does not use `license.workspace`, and every other crate does.**
   There is a three-line comment saying why. Read it. A manifest that explains
   its own exception is doing something most manifests do not. Then notice that
   it says "alone among the four" while the workspace root now lists five
   members. `wh-tui` arrived later and nobody updated the comment. Prose drifts
   when code moves, and it is worth spotting.

## 5. Exercise

Requirements only. Work it out from them.

1. `cargo test` at the root of this sandbox currently fails. Run it, read the
   error, and understand what it is telling you before you fix anything. The
   comment in `Cargo.toml` explains it if you want to check yourself afterwards.
2. Create the first unit crate as a library, at `units/u00-toolchain`. Its
   package name should be `u00-toolchain`.
3. Make it inherit the edition from the workspace rather than stating its own.
4. Add one test that asserts something true, so `cargo test` at the root reports
   one passing test rather than zero.
5. Get `cargo test`, `cargo clippy` and `cargo fmt --check` all clean at the
   root. Treat a clippy warning as a failure from here on.

You will have to run `cargo new` yourself. Nothing in this repo will scaffold it
for you, by design.

## 6. Compare and critique

Put your `units/u00-toolchain/Cargo.toml` next to
`keyboard-cli/crates/wh-proto/Cargo.toml` and answer three questions in
`docs/critiques/u00.md`:

1. What is in theirs that is not in yours, and does yours need it?
2. `wh-proto` pushes `serde_json` into `[dev-dependencies]`. What would break,
   or fail to break, if it were a normal dependency instead?
3. The workspace root declares `[workspace.package]` so members can inherit.
   What is the cost of that? What becomes harder to see?

## 7. Self-check

Answer without looking:

1. What does a Cargo workspace share between its members, and what does each
   member keep to itself?
2. What can you tell about `wh-proto` from its `Cargo.toml` alone, and why can
   you not tell from it whether any function in that crate opens a file?
3. What is the difference between `cargo test` failing and `cargo clippy`
   complaining, and why does this project treat them the same?
