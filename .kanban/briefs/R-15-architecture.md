# Review brief R-15 — facet: architecture

You review ONE facet of card R-15. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want search hits, aggregations and cat listings as tables, so that I read Elasticsearch answers like query results.

## Scope

- new `src/es/reply.rs`
- `src/model/sort.rs`: `value_kind` knows the ES types

## Out of scope

- sending requests

## Acceptance criteria

- [ ] hits: columns `_index`, `_id`, `_score`, then each `_source` leaf as a dotted column (`customer.city`) in first-seen order over the hits; arrays and objects inside arrays as compact JSON text; a missing field is NULL; `type_name` per column from its JSON values: all integers `long`, numbers `double`, strings `keyword`, booleans `boolean`, mixed `keyword`
- [ ] aggregations: one set per top-level aggregation: `buckets` → `key` (`key_as_string` when present), `doc_count`, then each sub-aggregation's `value` as a column named after it; a metric aggregation → one row with its numeric fields
- [ ] a top-level JSON array of objects (`_cat` with `format=json`) → one row per object, columns first-seen; ES SQL (`columns`+`rows`) and ES|QL (`columns`+`values`) → those columns with their `type` as `type_name`
- [ ] anything else (e.g. `GET /`) → columns `path`, `value`, one row per leaf
- [ ] `value_kind` maps the ES types of the architecture (tested)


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
