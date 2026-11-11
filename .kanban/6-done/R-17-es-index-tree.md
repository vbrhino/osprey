---
id: R-17
title: Elasticsearch: index tree
type: build
complexity: standard
depends_on: [R-16]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to see my indices and aliases and their fields, so that I know what I can query.

## Scope

- new `src/ui/index_tree.rs` (+ `pub mod index_tree;` in `src/ui/mod.rs`)

## Out of scope

- placing it in the connections tree (R-19)

## Acceptance criteria

- [x] `request()` returns `ListIndices` once until answered or failed; `apply` takes only the awaited `EsListed { index: None }` / failure
- [x] `show`: a filter box (substring, case-insensitive), then indices and aliases sorted by name, each with its detail in weak text; expanding a row sends `ListFields` once (pending tracked per index) and lists the fields (name + type weak); a failure shows its message and re-requests on the next expand
- [x] a click on an index or alias name returns `Open(name)`; long lists use `ScrollArea::show_rows`
- [x] tested with egui frames like `src/ui/key_tree.rs` tests (read them as the model)

## Artifacts

- brief (= plan): `.kanban/briefs/R-17.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-17-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 15:14 kanban-flow: implement on sonnet
- 2026-11-11 15:19 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 15:30 overseer: functional accept — UAT: indices + alias with detail in the tree → 6-done
