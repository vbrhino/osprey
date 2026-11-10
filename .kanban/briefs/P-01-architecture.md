# Review brief P-01 — facet: architecture

You review ONE facet of card P-01. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want the new dependencies pinned and every new module file present, so that later cards fill one file each.

## Scope

- `Cargo.toml`: the three lines of the brief
- `src/lib.rs`: `pub mod ai;`
- `src/model/mod.rs`, `src/store/mod.rs`, `src/ui/mod.rs`, new `src/ai/mod.rs`: declarations as in `architecture.md`
- new files with one `//!` line each: `store/settings.rs`, `store/tabs.rs`, `store/ai.rs`, `model/export.rs`, `model/plan.rs`, `ai/context.rs`, `ai/tasks.rs`, `ai/runner.rs`, `ui/run_gate.rs`, `ui/cell_view.rs`, `ui/complete.rs`, `ui/palette.rs`, `ui/plan_view.rs`, `ui/tabs.rs`, `ui/ai_panel.rs`, `ui/settings.rs`

## Out of scope

- any logic

## Acceptance criteria

- [ ] `cargo build`, clippy, fmt and `cargo test -q` are green
- [ ] `[dependencies]` gains exactly the three lines of the brief
- [ ] every file of the module tree in `architecture.md` exists and is declared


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
