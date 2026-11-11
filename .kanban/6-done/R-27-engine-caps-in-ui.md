---
id: R-27
title: The UI hides what an engine cannot do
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

As a user of a Redis or Elasticsearch connection, I want no Explain button and no empty database picker, so that the screen only offers what works.

## Scope

- `src/ui/app/**` (editor bar, connection bar)
- `src/ui/index_tree.rs`

## Out of scope

- new features

## Acceptance criteria

- [x] the Explain button is not shown on a tab whose link kind has `caps().explain == false` (Redis, Elasticsearch); still shown for SQL Server (tested)
- [x] the connection bar's database picker is not shown when `caps().databases == false`; for Elasticsearch the bar shows the default index as weak text when set (tested)
- [x] the index tree's doc count is the number of top-level documents (`GET /_cat/count/<index>?format=json` per listed index, in the same ListIndices round), not Lucene docs including nested ones (tested with a fake response)
- [x] an index or alias name the tree truncates keeps its full name as hover text and as accessible label (tested: the label of the `shop-orders-2026` row contains the full name)

## Artifacts

- brief (= plan): `.kanban/briefs/R-27.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-27-*.md`

## Log

- 2026-11-11 `1-requirement` — found in the overseer's Elasticsearch UAT run (2026-11-11).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 15:31 kanban-flow: implement on sonnet
- 2026-11-11 15:44 kanban-flow: STOPPED for the overseer: rework round 2 ended without a report
- 2026-11-11 overseer: re-review ended without a report; r1 findings checked by hand (hover, count fallback, request paths, Explain per kind, weak default index); empty-index/Redis bar test overruled (covered by caps().databases). index_tree.rs conflict with R-28 (two new tests) resolved keeping both. Merged; 975 unit, 8 UAT, 6 live ES green.
- 2026-11-11 15:46 overseer: functional accept — Explain/picker hidden per caps; top-level doc count; full name on hover → 6-done
