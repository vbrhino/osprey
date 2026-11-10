# Review brief P-14 — facet: architecture

You review ONE facet of card P-14. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to export a result set to a file, copy it, and see a selected cell in a viewer, so that results leave the app in the shape I need.

## Scope

- `src/ui/app.rs`: results toolbar, export thread, cell viewer panel, tests

## Out of scope

- pinning (P-24)

## Acceptance criteria

- [ ] the results toolbar has `Export ▾` (one entry per `Format`) and `Copy ▾` (one per format, whole set)
- [ ] export: `rfd::FileDialog` save dialog with the format's extension and a name `result-<n>.<ext>`; the write runs on a thread with a clone of the set; the status shows `exporting…` then `exported N rows to <file>` or the error
- [ ] copy: writes the whole set in the chosen format to the clipboard; above 100 000 rows it asks to export instead
- [ ] a selected cell shows in a bottom panel via `show_cell` (resizable, closable)
- [ ] INSERT exports name the table `[dbo].[export]` unless the SQL is a single `SELECT … FROM x`, then `x` (best effort, tested)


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
