# Review brief S-09 — facet: architecture

You review ONE facet of card S-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the health pill to stay current for the connection I look at, so that it is useful without asking.

## Scope

- `src/ui/link.rs`: `Backend::health()`, `Link.health: Option<Health>`
- `src/ui/app/**`: poll and show
- `src/ui/settings.rs`: `Server health` on/off (default on)
- a UAT screenshot step

## Out of scope

- history of figures

## Acceptance criteria

- [ ] on `Connected` and then every 60 s each open link is asked for health (not while a health request of that link is pending); `Event::Health` stores it on the link; `HealthFailed` keeps the last figures and marks the pill unknown (tested with fake handles and a fake clock or `ctx.input(|i| i.time)`)
- [ ] the connection bar shows `show_health` for the active tab's link at its right end; switching tabs switches the figures (tested)
- [ ] the setting off stops polling and hides the pill (tested)
- [ ] UAT scenarios that connect take a screenshot with the pill visible; one scenario opens the popup on SQL Server and asserts an item `Log` exists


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
