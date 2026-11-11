---
id: R-27
title: The UI hides what an engine cannot do
type: build
complexity: standard
depends_on: []
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user of a Redis or Elasticsearch connection, I want no Explain button and no empty database picker, so that the screen only offers what works.

## Scope

- `src/ui/app/**` (editor bar, connection bar)
- `src/ui/index_tree.rs`

## Out of scope

- new features

## Acceptance criteria

- [ ] the Explain button is not shown on a tab whose link kind has `caps().explain == false` (Redis, Elasticsearch); still shown for SQL Server (tested)
- [ ] the connection bar's database picker is not shown when `caps().databases == false`; for Elasticsearch the bar shows the default index as weak text when set (tested)
- [ ] the index tree's doc count is the number of top-level documents: use `GET /_cat/indices?format=json&h=index,health,docs.count&pri` is not enough (nested docs count); take `GET /<index>/_count` per index or `_stats/docs` primaries minus nested — simplest correct: `/_cat/count/<index>?format=json` per listed index, asked in the same ListIndices round (tested with a fake response)
- [ ] an index or alias name the tree truncates keeps its full name as hover text and as accessible label (tested: the label of the `shop-orders-2026` row contains the full name)

## Artifacts

- brief (= plan): `.kanban/briefs/R-27.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-27-*.md`

## Log

- 2026-11-11 `1-requirement` — found in the overseer's Elasticsearch UAT run (2026-11-11).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
