---
id: F-06
title: Auto-refresh a result; compare with previous run
type: build
complexity: standard
depends_on: [F-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a DBA watching activity or waits, I want a tab to refresh itself and show what changed, so that I see trends without re-running.

## Scope

- result tab: refresh every 10 / 30 / 60 s, stop button, changed cells highlighted one cycle
- `delta-key` scripts: `Compare with previous run` turns numeric columns into differences and per-second rates

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] minimum 10 s; a hidden tab sends nothing; a failed run stops the loop and shows the error (tested with a fake clock)
- [x] a read-only profile refreshes only gate-approved scripts
- [x] waits with two snapshots 30 s apart give non-negative deltas (tested on data, live check optional)

## Artifacts

- brief (= plan): `.kanban/briefs/F-06.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-06-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:16 kanban-flow: implement on sonnet
- 2026-11-12 10:25 kanban-flow: STOPPED for the overseer: verify red after merge
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
