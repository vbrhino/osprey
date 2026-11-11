---
id: R-13
title: Elasticsearch: console parser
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

As a user, I want to type requests as in Kibana Dev Tools, so that what I know works in the app.

## Scope

- new `src/es/mod.rs` (`pub mod console;`), `src/es/console.rs`, `pub mod es;` in `lib.rs`

## Out of scope

- the gate (R-14)
- sending requests

## Acceptance criteria

- [x] `parse_console("GET /orders/_search\n{\"size\": 1}")` → one `EsRequest { Get, "/orders/_search", Some("{\"size\": 1}") }`; a path without leading `/` gets one; method case-insensitive
- [x] two requests separated by blank lines; a request without body → `None`; body lines kept as written (NDJSON stays multi-line), trailing blank lines trimmed
- [x] `#` and `//` lines outside a body are skipped; text before the first request line (other than comments/blank) → `Err` naming the line number; an unknown method word at column 0 is body text of the previous request
- [x] query string kept in `path` (`/_cat/indices?v`)

## Artifacts

- brief (= plan): `.kanban/briefs/R-13.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-13-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 10:20 kanban-flow: implement on local
- 2026-11-11 10:30 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 11:11 overseer: functional accept — console parse per AC → 6-done
