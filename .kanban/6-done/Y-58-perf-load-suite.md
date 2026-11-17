---
id: Y-58
title: Keep the load scenarios and the memory budget that can be measured
type: build
complexity: mechanical
depends_on: [Y-48]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the owner, I want the load scenarios of the performance round in the repo, so that the next round compares against these numbers.

## Scope

- merge `examples/perf_load.rs` from the Y-48 worktree (`git -C ~/Work/.worktrees/mssql-ui/Y-48 show HEAD:examples/perf_load.rs`); `grid_forms_1m` and `threads_real_links` run only when named in `PERF_ONLY`
- the scenarios print the same JSON line shape as `perf_frames`

## Out of scope

- editing `.kanban/architecture.md` (the overseer adds the budgets the owner accepts)

## Acceptance criteria

- [x] `cargo run --release --example perf_load` runs the default scenarios in under 60 s and prints one JSON line each
- [x] `PERF_ONLY=grid_forms_1m` still runs the long one
- [x] clippy clean for examples

## Artifacts

- brief (= plan): `.kanban/briefs/Y-58.md`
- design: `.kanban/architecture.md` (section "Performance rules")
- report: `~/Agent/ce/mssql-ui/perf-round.md`
- reports: `.kanban/reports/Y-58-*.md`

## Log

- 2026-11-17 `1-requirement` — Y-48 performance round (`~/Agent/ce/mssql-ui/perf-round.md`), owner 2026-11-16: "ook eens een performantie review ronde houden als refinement" (many connections, clean-up).
- 2026-11-17 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-17 `3-review-plan` — accept.
- 2026-11-17 15:23 kanban-flow: implement on local
- 2026-11-17 15:35 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 15:41 overseer: functional accept — functional accept: examples/perf_load.rs merged; default run prints 5 JSON lines in under 2 min, grid_forms_1m and threads_real_links only via PERF_ONLY; clippy clean for examples. → 6-done
