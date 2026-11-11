# Review brief S-01 — facet: architecture

You review ONE facet of card S-01. You do not fix anything; you do not commit.

## The card
## Story

As a user who does not write Elasticsearch DSL, I want a search box and filter chips turned into a correct request, so that I can find documents without knowing the query language.

## Scope

- new `src/es/index_query.rs` (+ `pub mod index_query;` in `src/es/mod.rs`)

## Out of scope

- UI (S-02..S-04)

## Acceptance criteria

- [ ] `IndexQuery::new("orders").console(&types)` → `GET /orders/_search` + a body with `size` 1000, `track_total_hits: true` and `query.match_all`
- [ ] each row of the operator table in the architecture produces its clause (table-driven test per ES type and operator); NotEquals and IsNull go to `must_not`; the search text becomes `simple_query_string` with `fields ["*"]`, `default_operator and`, `lenient true`; an empty search and empty chips are left out
- [ ] values are JSON-escaped (a value with `"`, `\\` and newline round-trips through `serde_json::from_str` of the body); a number filter with `1; x` is refused with a message naming the field
- [ ] order: `sort` on the field; on a `text` field `<field>.keyword` when `types` has it, else `Err("\"<field>\" is full text and cannot be sorted")`; `cycle_order` asc → desc → off; `operators(es_type)` per the table, default first (tested)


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
