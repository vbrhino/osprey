---
id: S-01
title: Elasticsearch: search and filters as a request
type: build
complexity: standard
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who does not write Elasticsearch DSL, I want a search box and filter chips turned into a correct request, so that I can find documents without knowing the query language.

## Scope

- new `src/es/index_query.rs` (+ `pub mod index_query;` in `src/es/mod.rs`)

## Out of scope

- UI (S-02..S-04)

## Acceptance criteria

- [x] `IndexQuery::new("orders").console(&types)` → `GET /orders/_search` + a body with `size` 1000, `track_total_hits: true` and `query.match_all`
- [x] each row of the operator table in the architecture produces its clause (table-driven test per ES type and operator); NotEquals and IsNull go to `must_not`; the search text becomes `simple_query_string` with `fields ["*"]`, `default_operator and`, `lenient true`; an empty search and empty chips are left out
- [x] values are JSON-escaped (a value with `"`, `\\` and newline round-trips through `serde_json::from_str` of the body); a number filter with `1; x` is refused with a message naming the field
- [x] order: `sort` on the field; on a `text` field `<field>.keyword` when `types` has it, else `Err("\"<field>\" is full text and cannot be sorted")`; `cycle_order` asc → desc → off; `operators(es_type)` per the table, default first (tested)

## Artifacts

- brief (= plan): `.kanban/briefs/S-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-01-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 21:27 kanban-flow: implement on sonnet
- 2026-11-11 21:37 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
