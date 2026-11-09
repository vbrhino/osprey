# Review brief M-02 — facet: architecture

You review ONE facet of card M-02. You do not fix anything; you do not commit.

## The card
## Story

As a user running a script, I want `GO` lines to separate batches the way SSMS does, so that scripts with several batches run as written.

## Scope

- `src/sql/batch.rs`: `split_batches` and its tests

## Out of scope

- `GO <count>` repetition
- any other file

## Acceptance criteria

- [ ] `"SELECT 1\nGO\nSELECT 2"` → `["SELECT 1", "SELECT 2"]`
- [ ] `go`, `Go` and `  GO  ` (alone on a line, any case, surrounding whitespace) split; `GOTO x` and `SELECT 1 GO` do not
- [ ] a `GO` line inside a multi-line '…' string (including one with an escaped `''`), a multi-line /* */ comment, or a multi-line [..] identifier does not split
- [ ] `\r\n` line endings split the same as `\n`, and no `\r` remains in the batches
- [ ] batches are trimmed; empty or whitespace-only batches (e.g. a trailing GO, `GO\nGO`) are dropped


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
