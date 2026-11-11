# Review brief R-20 — facet: architecture

You review ONE facet of card R-20. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want sorting a million text rows to take under a second, so that local sort stays instant on big results.

## Scope

- `src/model/sort.rs`

## Out of scope

- other sort kinds

## Acceptance criteria

- [ ] text keys are case-folded once per row before sorting (ASCII rows without allocation where possible, e.g. compare with `eq_ignore_ascii_case`-style byte folding; non-ASCII rows folded into an owned `String` once)
- [ ] every existing `model::sort` test passes unchanged (order identical, stable, NULL placement)
- [ ] a new test: non-ASCII case pairs (`Élan` / `élan` / `Zebra`) sort as before
- [ ] `PERF_ONLY=sort_text_1m cargo run --release --example perf_core` before and after: report both medians; after ≤ 1000 ms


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
