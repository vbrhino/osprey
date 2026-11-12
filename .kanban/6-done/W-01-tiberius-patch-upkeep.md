---
id: W-01
title: Driver patch: re-apply script and upstream proposal
type: build
complexity: mechanical
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the owner, I want the tiberius patch kept as a small, re-appliable diff and ready to propose upstream, so that we can return to the registry crate one day.

## Scope

- `scripts/tiberius-patch.sh`: `diff` prints the patch against the pristine 0.13.0 (commit `b265dee`), `apply <dir>` applies it to a newer tiberius source tree and reports conflicts
- the PR proposal text (motivation, API, tests) written to `/Users/rhino/Agent/ce/mssql-ui/tiberius-upstream-pr.txt` (outside the repo; nothing is sent)

## Out of scope

- opening the PR (the owner decides)

## Acceptance criteria

- [x] `scripts/tiberius-patch.sh diff` prints a diff of 5 files (+87/−17 today)
- [x] `apply` on a fresh copy of the registry 0.13.0 source reproduces `vendor/tiberius` exactly (report the check)
- [x] the proposal text exists and names the three changes and their tests

## Artifacts

- brief (= plan): `.kanban/briefs/W-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/W-01-*.md`

## Log

- 2026-11-12 `1-requirement` — from the owner's decisions of 2026-11-12 (row limit 100 000 with load more / load all after a count; keep the tiberius patch maintainable).
- 2026-11-12 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-12 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 15:56 kanban-flow: implement on sonnet
- 2026-11-12 15:59 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 16:21 overseer: functional accept — verified 2026-11-12 16:20: 1457 unit, live SQL 105 (pause, load more, count) / Redis 30 / ES 13, UAT 13 → 6-done
