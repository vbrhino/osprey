# Review brief F-06 — facet: architecture

You review ONE facet of card F-06. You do not fix anything; you do not commit.

## The card
## Story

As a DBA watching activity or waits, I want a tab to refresh itself and show what changed, so that I see trends without re-running.

## Scope

- result tab: refresh every 10 / 30 / 60 s, stop button, changed cells highlighted one cycle
- `delta-key` scripts: `Compare with previous run` turns numeric columns into differences and per-second rates

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] minimum 10 s; a hidden tab sends nothing; a failed run stops the loop and shows the error (tested with a fake clock)
- [ ] a read-only profile refreshes only gate-approved scripts
- [ ] waits with two snapshots 30 s apart give non-negative deltas (tested on data, live check optional)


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
