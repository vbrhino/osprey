# Review brief F-15 — facet: architecture

You review ONE facet of card F-15. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want logical reads and CPU per table after a run, so that tuning shows its effect.

## Scope

- editor toggle `IO/Time`: sends `SET STATISTICS IO, TIME ON` with the run; info messages parsed into a per-statement table with totals

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a two-table join shows two rows plus totals (parser tested on English messages)
- [ ] raw messages stay available; non-English messages fall back to raw text
- [ ] toggle off sends no `SET`


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# F-15 review — architecture, round 2

Checked `git diff c41c3e4..HEAD` (1a9e487). fmt, clippy `-D warnings` and `cargo test -q` are green.

## Round 1 findings

- **OFF skipped after a failed batch** — fixed. The statistics `SET` now runs in the worker as `Plans::Statistics` (`worker.rs:944`) through the same on/off request as the plan modes, so OFF is sent after a failed batch and skipped only for cancel or lost connection, as for plans. `collects()` is narrowed to `Estimated | Actual` (`worker.rs:957`), so no plan is collected for statistics. `runs()` stays true for it, so the script runs.
- **UI splicing SQL and `if/else if` chain** — fixed. `with_statistics` and the `GO` wrapping are gone. `run.rs` passes `statistics` through `Backend::execute` and `Command::Execute`, and the Elastic branch is back to its original two-way form.
- **`Collected` and the 1 MiB cap** — optional in round 1; unchanged, acceptable.
- **Messages tab for any info message** — acceptable scope growth; unchanged.

## New defects from the fix

None. The new `statistics` field on `Command::Execute` and `Backend::execute` is minimal, and all call sites are updated. The toggle is drawn only for MSSQL (`view.rs`). The Kv backend ignores the flag.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
