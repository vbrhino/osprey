# Review brief R-22 — facet: architecture

You review ONE facet of card R-22. You do not fix anything; you do not commit.

## The card
## Story

As a user of databases with thousands of tables, I want the object tree to stay smooth, so that a schema with 10 000 tables does not slow down every frame.

## Scope

- `src/ui/explorer.rs`

## Out of scope

- other trees

## Acceptance criteria

- [ ] `show` no longer clones nodes or removes and re-inserts map entries per frame (borrow instead; `src/ui/explorer.rs` ~224-231)
- [ ] a long object list under one node is drawn with `ScrollArea::show_rows` (or an equivalent that lays out only visible rows)
- [ ] all existing explorer tests pass unchanged
- [ ] `explorer_10k` p95 ≤ 4 ms (baseline 20,5 ms); report before/after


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

# R-22 — review architecture r1

Scope check: `git diff build...HEAD` touches only `src/ui/explorer.rs`. No signature, module, `Cargo.toml` or threading change. `cargo fmt --check` and `clippy -D warnings` are clean; `cargo test -q` passes in the doc-test step I ran. Per `R-22-implement-r1.md`, `explorer_10k` p95 went from 30,4 ms to about 0,2 ms against the 4 ms budget. I did not re-run the perf example.

## Findings

- `src/ui/explorer.rs` (`show_children_rows`, `Node::Objects` arm) — the `Vec<&Item>` of matching rows is collected on every frame for every open objects branch, not only while a filter is set. The implement report says "only while a filter is set", which is wrong. It is a pointer-only O(n) pass, so it is cheap at 10k, but it is the one remaining per-frame O(n) cost. Skip the collect when `filter.is_empty()` and index `items` directly. Non-blocking.
- `src/ui/explorer.rs` (`show_rows`) — it assumes equal row heights. An expanded table with open columns inside a windowed list makes `above` mis-estimate, so rows jump and the scroll bar is short. The doc comment and the report both name this limit, and egui's own `show_rows` has the same limit. Acceptable for this card, but it should be parked as a follow-up.
- `src/ui/explorer.rs` (`show_children`) — `std::mem::take` leaves an empty `Vec` in the entry while the rows draw. A panic in a row would lose the cached items. The old `remove`/`insert` had the same exposure, so there is no regression. No action.

No over-engineering. `show_rows` and `tree_row_height` are two small private functions and no new types or traits were added. Passing `&Node` instead of a closure to `retry_toggled` is a simplification. Every acceptance criterion in the card is met.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
