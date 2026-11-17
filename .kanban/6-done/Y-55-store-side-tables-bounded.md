---
id: Y-55
title: Bound the store's side tables
type: build
complexity: standard
depends_on: [Y-54]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a long-time user, I want the local store to stay small, so that recent objects and saved index views do not grow forever.

## Scope

- `recent_objects`: at most 500 rows per server; a touch past that deletes the oldest `last_used` rows of that server in the same transaction
- `index_views`: rows untouched for 180 days are pruned at startup next to `prune_history`

## Out of scope

- history (already bounded)

## Acceptance criteria

- [x] store test: 600 touches on one server leave 500 rows, the newest; another server's rows are untouched
- [x] store test: a view older than 180 days is gone after startup pruning, a fresh one stays
- [x] a pruning failure is logged and does not stop startup

## Artifacts

- brief (= plan): `.kanban/briefs/Y-55.md`
- design: `.kanban/architecture.md` (section "Performance rules")
- report: `~/Agent/ce/mssql-ui/perf-round.md`
- reports: `.kanban/reports/Y-55-*.md`

## Log

- 2026-11-17 `1-requirement` — Y-48 performance round (`~/Agent/ce/mssql-ui/perf-round.md`), owner 2026-11-16: "ook eens een performantie review ronde houden als refinement" (many connections, clean-up).
- 2026-11-17 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-17 `3-review-plan` — accept.
- 2026-11-17 18:01 kanban-flow: implement on local
- 2026-11-17 18:18 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 18:20 overseer: functional accept — functional accept: recent_objects capped at 500 per server (oldest out, other servers untouched); index_views pruned after 180 days at startup; a failing prune does not stop startup; 2027 unit green. → 6-done
