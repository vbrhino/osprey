# Review brief P-35 — facet: architecture

You review ONE facet of card P-35. You do not fix anything; you do not commit.

## The card
## Story

As an implementer of the app cards, I want the App's methods grouped by concern in small files, so that a card reads and edits only the part it wires.

## Scope

- move `impl App` methods and free helper fns out of `src/ui/app.rs` into `src/ui/app/{connection,panels,run,view}.rs`

## Out of scope

- tests (moved in P-34); any behaviour change

## Acceptance criteria

- [ ] `src/ui/app.rs` keeps only `Keychain`, `App` (struct), `new`, `with_worker`, `drain_events`, `open_store`, `now_ms` and the `eframe::App` impl, under ~400 lines
- [ ] the four child files hold the other methods, grouped as the brief lists
- [ ] the same tests pass, by name and count, as before the move; the diff is moves plus `mod`/`use`/visibility lines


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
