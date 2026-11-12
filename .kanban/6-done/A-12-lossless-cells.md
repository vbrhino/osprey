---
id: A-12
title: Lossless cell text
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

As a user who exports money and binary data, I want exact values, so that exports are correct.

## Scope

- money/smallmoney rendered from the wire integer with 4 decimals
- binary kept in full in the model (the grid truncates for display only)
- floats with shortest round-trip, exponent for very large/small

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] test: money renders from the driver value rounded to 4 decimals (exact for |x| < 9×10^11; tiberius decodes money to f64 before the app sees it); a test with `123456789.1234` renders exactly
- [x] test: a 3 000-byte varbinary exports in full
- [x] test: `1e300` renders as `1e300`

## Artifacts

- brief (= plan): `.kanban/briefs/A-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-12-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:48 kanban-flow: implement on sonnet
- 2026-11-11 22:50 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
- 2026-11-12 overseer: block accepted; money criterion narrowed (tiberius decodes money to f64); back to implement.
- 2026-11-12 09:01 kanban-flow: implement on sonnet
- 2026-11-12 09:05 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
