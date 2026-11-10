# Review brief P-09 — facet: architecture

You review ONE facet of card P-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want one place that decides whether a run needs a confirmation, and a dialog that shows what I am confirming, so that writes on sensitive databases never happen by accident.

## Scope

- `src/ui/run_gate.rs`: `Gate`, `ConfirmKind`, `decide`, `ConfirmDialog`, tests

## Out of scope

- wiring (P-10)

## Acceptance criteria

- [ ] read-only, override off → `Run { allow_write: false }` (the worker refuses writes itself)
- [ ] read-only, override on → `Confirm { Override, reason }`; reason = the gate's text, or `no write detected` when `check_read_only` passes
- [ ] not read-only, confirm on, `check_read_only` refuses → `Confirm { Write, reason }`; passes → `Run { allow_write: false }`
- [ ] not read-only, confirm off → `Run { allow_write: false }`
- [ ] the dialog shows the kind as title (`Run with writes allowed?` / `This script writes`), the database, the reason and the first 10 lines of the SQL; `Confirm` → `Some(true)`, `Cancel` or Esc → `Some(false)`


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
