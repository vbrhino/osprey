# Review brief N-09 — facet: architecture

You review ONE facet of card N-09. You do not fix anything; you do not commit.

## The card
## Story

As the explorer, I want the DB thread to answer a node request with its children, so that the tree loads level by level without blocking the UI.

## Scope

- `src/db/worker.rs`: the `Explore` arm
- `tests/live.rs`: live tests

## Out of scope

- caching (the UI does)
- the read-only gate (catalog queries bypass it)

## Acceptance criteria

- [ ] `Explore { request_id, node }` → `Explored { request_id, node, items }` from `catalog::children`; an error → `ExploreFailed` with the message; not connected → `ExploreFailed` with `not connected` (unit test)
- [ ] live: `Databases` contains `master`; a database `mssql_ui_live` with table `dbo.t (id int not null, name nvarchar(50) null)`, created by the test on a non-read-only connection if missing, shows schema `dbo`, table `t`, and columns `id`/`int not null`, `name`/`nvarchar(50) null` in that order
- [ ] an `Explore` does not change the context (no `ContextChanged` after it)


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
