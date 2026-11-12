# Review brief T-13 — facet: code-guidelines

You review ONE facet of card T-13. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want PRINT output, row counts and every error of a batch, so that the app can show what a script did.

## Scope

- vendor `tiberius 0.13.0` under `vendor/tiberius` with a minimal patch, wired with `[patch.crates-io]` in `Cargo.toml`: `QueryItem` (or a side channel on `QueryStream`) yields `Info` messages and `Done*` row counts; errors after the first are kept
- a `vendor/tiberius/PATCH.md`-free approach: the diff is described in the crate's top-level doc comment and in `.kanban/architecture.md` Libraries

## Out of scope

- using the messages in the UI (A-13, F-15)

## Acceptance criteria

- [ ] a live test on 14330 (`tests/live.rs`): `PRINT 'hello'; SELECT 1; UPDATE ... ` on a temp table yields the info message, the row, and the done count, in order
- [ ] two errors in one batch are both reported
- [ ] the diff against upstream 0.13.0 is small and listed (report `git diff --stat` of the vendor dir against the pristine copy)
- [ ] all existing tests green


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# T-13 review: code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean. Vendor diff vs pristine tiberius-0.13.0 (registry copy) is 6 files, ~100 lines.

Findings (non-blocking):
- vendor/tiberius/src/tds/stream/query.rs:poll_next/`surfaces` — token→item predicate is written twice (poll_next match and `surfaces`); drift risk if one changes. Acceptable for a minimal patch.
- vendor/tiberius/src/tds/stream/query.rs:2 — new `use crate::tds::codec::{..}` placed after `tds::stream` import; rustfmt order differs (vendor not fmt-checked). Cosmetic.
- vendor/tiberius/src/tds/codec/token/token_info.rs — `Clone` derived on `TokenInfo`, unused in repo. Cosmetic.

No `#[allow]` added (two removed), no dead code in app code, worker.rs match arm exhaustive, live tests borrow/format sensibly.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
