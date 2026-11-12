# Review brief T-12 — facet: architecture

You review ONE facet of card T-12. You do not fix anything; you do not commit.

## The card
## Story

As a user with very large results, I want sort, export and pin to share the set, so that a 2 GiB set is never copied on the UI thread.

## Scope

- `sets: Vec<Arc<ResultSet>>`, `pinned: Vec<(String, Arc<ResultSet>)>`; `set_at` via `Arc::make_mut`; sort, export, pin use `Arc::clone`; test helpers return `Arc<ResultSet>`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] no `ResultSet` `.clone()`/`.cloned()` in `src/ui` outside tests
- [ ] `clone_set_1m` measures the share and reads < 0.01 ms
- [ ] rows arriving during an export leave the file at the row count it started with (tested)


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
