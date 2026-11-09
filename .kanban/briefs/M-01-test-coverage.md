# Review brief M-01 — facet: test-coverage

You review ONE facet of card M-01. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want a compiling crate with every dependency pinned and the full module tree present, so that later cards only fill in one file each and never touch Cargo.toml or mod declarations.

## Scope

- `Cargo.toml` exactly as in the brief
- `.cargo/config.toml` (shared target dir)
- `src/lib.rs`, every `mod.rs`, every module file from `architecture.md` (empty but for a `//!` line)
- `src/main.rs` opening an empty window titled `mssql-ui`

## Out of scope

- any logic in a module file
- tests
- examples/, tests/ directories

## Acceptance criteria

- [ ] `cargo build` succeeds; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean
- [ ] `Cargo.toml` matches the brief byte for byte in its `[dependencies]` section
- [ ] every file in the module tree of `architecture.md` (except `examples/`, `tests/`) exists and is declared
- [ ] `cargo run` opens a window titled `mssql-ui` (checked by the overseer)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
