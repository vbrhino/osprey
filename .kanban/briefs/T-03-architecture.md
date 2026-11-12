# Review brief T-03 — facet: architecture

You review ONE facet of card T-03. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want one page with every UAT scenario, its steps and screenshots, so that I review a run in a minute.

## Scope

- `tests/uat/support.rs`: `shot` appends `{scenario, step, file}` to `target/uat/steps.jsonl`; scenario drop writes pass/fail via `std::thread::panicking()`
- new `examples/uat_report.rs` → `target/uat/report.html`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] after a UAT run plus `cargo run --example uat_report` the page lists every scenario with its steps and screenshots in order
- [ ] a failed scenario is marked failed and shows its last screenshot
- [ ] dark page, relative image paths, opens from `file://` with no network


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
