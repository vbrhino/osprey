---
id: Y-54
title: The document pane holds a document, not a result set
type: build
complexity: mechanical
depends_on: [Y-53]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who browses large ES results, I want closing a tab to free its rows, so that memory does not keep a set nobody shows.

## Scope

- `doc_view::Held` keeps the `Document`, the row and a cheap identity of the set (pointer + generation or the query id), not an `Arc<ResultSet>`
- the same check for `value_view`'s cache if it holds a set

## Out of scope

- the look of the pane

## Acceptance criteria

- [x] test: after the tab with a 100 000-row set closes, the set's `Arc::strong_count` drops to zero (a `Weak` kept by the test upgrades to None)
- [x] test: the document of a row is still read once over 10 frames

## Artifacts

- brief (= plan): `.kanban/briefs/Y-54.md`
- design: `.kanban/architecture.md` (section "Performance rules")
- report: `~/Agent/ce/mssql-ui/perf-round.md`
- reports: `.kanban/reports/Y-54-*.md`

## Log

- 2026-11-17 `1-requirement` — Y-48 performance round (`~/Agent/ce/mssql-ui/perf-round.md`), owner 2026-11-16: "ook eens een performantie review ronde houden als refinement" (many connections, clean-up).
- 2026-11-17 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-17 `3-review-plan` — accept.
- 2026-11-17 17:54 kanban-flow: implement on local
- 2026-11-17 18:01 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-17 18:20 overseer: functional accept — functional accept: doc pane holds a Weak to the set plus the document; a closed tab frees its rows (Weak upgrade None test); document still read once over 10 frames; 2027 unit green. → 6-done
