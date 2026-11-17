---
id: Y-57
title: One clock helper
type: build
complexity: mechanical
depends_on: [Y-56]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a maintainer, I want one `now_ms`, so that four copies cannot drift.

## Scope

- one `pub fn now_ms() -> i64` in a shared module (e.g. `src/clock.rs`); `src/ui/app.rs`, `src/pulsar/worker.rs`, `src/store/recents.rs`, `src/store/views.rs` use it

## Out of scope

- any behaviour change

## Acceptance criteria

- [x] `grep -rn "fn now_ms" src` finds one definition
- [x] verify green

## Artifacts

- brief (= plan): `.kanban/briefs/Y-57.md`
- design: `.kanban/architecture.md` (section "Performance rules")
- report: `~/Agent/ce/mssql-ui/perf-round.md`
- reports: `.kanban/reports/Y-57-*.md`

## Log

- 2026-11-17 `1-requirement` — Y-48 performance round (`~/Agent/ce/mssql-ui/perf-round.md`), owner 2026-11-16: "ook eens een performantie review ronde houden als refinement" (many connections, clean-up).
- 2026-11-17 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-17 `3-review-plan` — accept.
- 2026-11-17 19:25 kanban-flow: implement on local
- 2026-11-17 19:30 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-17 19:30 overseer: functional accept — functional accept: one now_ms (grep finds one definition), four call sites use it; verify green. → 6-done
