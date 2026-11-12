# Review brief F-19 — facet: architecture

You review ONE facet of card F-19. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want a table's columns, indexes, keys and size in one view, so that I understand a table without scripting it.

## Scope

- table tab gets a Details view: columns (type, nullable, default, identity), indexes (keys, includes, unique, filter), FKs in/out, triggers, row count, data/index MB

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a composite FK shows all column pairs; included columns apart from keys
- [ ] size falls back to row count without `VIEW DATABASE STATE`
- [ ] loads once per open; live test on demo_shop.sales.orders


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# F-19 review — architecture, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.
Scope clean: no `Cargo.toml`, `lib.rs` or other-module changes; the DB thread owns the client; `std::sync::mpsc`; UI sends a command and drains events.

## Findings

- src/ui/app/details.rs:11 (called per frame from src/ui/app/view.rs:~507) — `load_details` skips only `Loading`/`Ready`, so a `Failed` tab re-sends `TableDetails` on every frame the Details view is on screen. The doc comment says "an answer that failed is asked for again" but nothing gates it: failure → next frame → new request → failure → ... A permanent failure (table dropped: `not found: ...`, no permission, dead reader) becomes an unbounded request loop against the server, with the error flickering between spinner and message. Breaks the criterion "loads once per open". Fix: also skip `Failed` (retry only on a fresh open of the view or an explicit user action). The test covers only the Loading/Ready path; add a `Failed` case asserting no second request.

## Not findings (checked)
- Event routing in `session.rs` and `failure_of` in `worker.rs` are complete for the new command/events.
- `awaiting_details` matching on `Loading(request_id)` correctly drops stale and closed-tab answers.
- Size fallback uses `sys.partitions`, not `dm_*`, and is unit-tested.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
