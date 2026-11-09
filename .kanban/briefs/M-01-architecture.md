# Review brief M-01 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
