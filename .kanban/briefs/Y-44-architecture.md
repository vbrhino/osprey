# Review brief Y-44 — facet: architecture

You review ONE facet of card Y-44. You do not fix anything; you do not commit.

## The card
## Story

As a user browsing an index, I want nested fields summarised and the meta columns hidden when they say nothing, so that the grid shows the document fields.

## Scope

- an array of objects shows as `2 lines` (the field's last path segment, singular/plural by count) in weak text; an object as `{3 fields}`; arrays of scalars as `a, b, c` cut at 60 chars
- `_index` shown only when the hits come from more than one index; `_score` only when the query has a scoring clause (search box text or a `match`); `_id` stays, weak, at the far right
- dates of a `date` field shown as `YYYY-MM-DD HH:MM` (UTC suffix `Z` dropped, tooltip the raw value)

## Out of scope

- the document pane (Y-45)

## Acceptance criteria

- [ ] live: `shop-orders-2026` match_all shows no `_index`/`_score`, `lines` as `2 lines` style text, `_id` last
- [ ] live: searching `paid` shows `_score`; searching `shop-orders*` (an alias over one index) still hides `_index`
- [ ] test: export and copy keep the raw JSON of `lines` (display only)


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

# Y-44 review — architecture (r2)

fmt, clippy -D warnings, cargo test: all green.

r1 findings
- `_score` scanned filter context — FIXED. `scores` now starts at `query`, skips filter/must_not/post_filter/aggs/highlight, and requires a clause body to be an object; tests cover filter chip, field named `match`, aggs, no body, bad JSON, and the console of an index tab end to end. No new defect seen.
- `1 statu` singular — FIXED. `singular`/`plural` handle ies/es/s, keep `status`/`address`-style names; no new defect seen.
- Contract drift — NOT FIXED. `column_widths` still has the extra `documents: bool` parameter and `GridView` the `documents` field, but `.kanban/architecture.md:456-457` and `:916-917` still list the old signature/struct (no .kanban change in `git diff build...HEAD`). The brief demands the exact listed public signatures. Fix: update both architecture.md entries (or drop the public param), one line each.

Changes since r1 that I checked (instant shape tightening, `column_types` laziness, `weak_column` match on `TabSource`, `spans_indexes`): no new defects.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
