# Review brief T-05 — facet: architecture

You review ONE facet of card T-05. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want one engine-carrying tree action and no duplicated tree data on App, so that adding a tree action is local.

## Scope

- `Tree::show(ui, &TreeCtx) -> Vec<TreeAsk>`; `TreeAction::Tree { profile_id, ask }` replaces `Explorer`, `OpenKey`, `OpenIndex`, `Kv`, `Es`
- `Explorer::databases()` and `KeyTree::kind_of(key)` replace `App.databases` and `App.key_kinds`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] `TreeAction` has one engine-carrying variant
- [ ] `App` has no `databases` and no `key_kinds`
- [ ] clicking a key still opens the command for its kind (existing test)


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
