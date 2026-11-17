# Review brief Y-58 — facet: architecture

You review ONE facet of card Y-58. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want the load scenarios of the performance round in the repo, so that the next round compares against these numbers.

## Scope

- merge `examples/perf_load.rs` from the Y-48 worktree (`git -C ~/Work/.worktrees/mssql-ui/Y-48 show HEAD:examples/perf_load.rs`); `grid_forms_1m` and `threads_real_links` run only when named in `PERF_ONLY`
- the scenarios print the same JSON line shape as `perf_frames`

## Out of scope

- editing `.kanban/architecture.md` (the overseer adds the budgets the owner accepts)

## Acceptance criteria

- [ ] `cargo run --release --example perf_load` runs the default scenarios in under 60 s and prints one JSON line each
- [ ] `PERF_ONLY=grid_forms_1m` still runs the long one
- [ ] clippy clean for examples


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
