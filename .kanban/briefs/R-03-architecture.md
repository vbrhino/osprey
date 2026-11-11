# Review brief R-03 — facet: architecture

You review ONE facet of card R-03. You do not fix anything; you do not commit.

## The card
## Story

As a tester, I want to start the real app on a store and keychain of my choosing, so that UI tests never touch the user's store or OS keychain.

## Scope

- `src/ui/app.rs`: `Keychain` public with public fields, `App::with_env`, `App::new` delegates to it

## Out of scope

- UAT tests (R-08)
- any behaviour change

## Acceptance criteria

- [ ] `pub struct Keychain` with the three public `fn` fields of the architecture; `Default` is the OS keychain as today
- [ ] `pub fn with_env(ctx: &egui::Context, store: Store, keychain: Keychain) -> App` installs the theme, spawns the same threads `App::new` spawns (repaint on `ctx`), uses `store` and `keychain`
- [ ] `App::new(cc)` is `with_env(&cc.egui_ctx, <default store>, Keychain::default())` plus today's handling of a store that fails to open (keep that path; `with_env` takes an opened `Store`)
- [ ] a test (egui_kittest `Harness::builder().build_eframe(|cc| App::with_env(&cc.egui_ctx, Store::open_in_memory()?, keychain))`) with a keychain whose functions panic shows the startup screen (a `Run` button exists) without calling the keychain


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
