---
id: V-03
title: Load all: count first, then confirm
type: build
complexity: standard
depends_on: [V-02]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user about to load a whole table, I want to know how many rows that is before I say yes, so that I do not load 40 million rows by accident.

## Scope

- Load all on a single-SELECT run: `SELECT COUNT_BIG(*) FROM (<select without ORDER BY>) AS q` on a short-lived second connection with the same profile (through the read-only gate), then `About N rows (M more). Load all?`; otherwise `The total is unknown. Load all?`

## Out of scope

- counting Redis or ES

## Acceptance criteria

- [x] pure fn `count_query(sql) -> Option<String>` (tested): one SELECT → wrapped count with ORDER BY dropped (also `TOP` kept, `ORDER BY` inside OVER() kept); two statements, EXEC, `SELECT … INTO`, a CTE → None
- [x] live: Load all on a paused 50 000-row run asks `About 50 000 rows (49 000 more)`; Yes loads all; No keeps the pause
- [x] the count runs on its own connection: the paused stream is untouched (live)

## Artifacts

- brief (= plan): `.kanban/briefs/V-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/V-03-*.md`

## Log

- 2026-11-12 `1-requirement` — from the owner's decisions of 2026-11-12 (row limit 100 000 with load more / load all after a count; keep the tiberius patch maintainable).
- 2026-11-12 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-12 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 16:13 kanban-flow: implement on sonnet
- 2026-11-12 16:18 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 16:21 overseer: functional accept — verified 2026-11-12 16:20: 1457 unit, live SQL 105 (pause, load more, count) / Redis 30 / ES 13, UAT 13 → 6-done
