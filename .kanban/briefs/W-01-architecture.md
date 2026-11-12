# Review brief W-01 — facet: architecture

You review ONE facet of card W-01. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want the tiberius patch kept as a small, re-appliable diff and ready to propose upstream, so that we can return to the registry crate one day.

## Scope

- `scripts/tiberius-patch.sh`: `diff` prints the patch against the pristine 0.13.0 (commit `b265dee`), `apply <dir>` applies it to a newer tiberius source tree and reports conflicts
- the PR proposal text (motivation, API, tests) written to `/Users/rhino/Agent/ce/mssql-ui/tiberius-upstream-pr.txt` (outside the repo; nothing is sent)

## Out of scope

- opening the PR (the owner decides)

## Acceptance criteria

- [ ] `scripts/tiberius-patch.sh diff` prints a diff of 5 files (+87/−17 today)
- [ ] `apply` on a fresh copy of the registry 0.13.0 source reproduces `vendor/tiberius` exactly (report the check)
- [ ] the proposal text exists and names the three changes and their tests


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
