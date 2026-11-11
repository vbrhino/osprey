---
id: R-22
title: Explorer: no per-frame cloning, only visible rows drawn
type: build
complexity: standard
depends_on: [R-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of databases with thousands of tables, I want the object tree to stay smooth, so that a schema with 10 000 tables does not slow down every frame.

## Scope

- `src/ui/explorer.rs`

## Out of scope

- other trees

## Acceptance criteria

- [x] `show` no longer clones nodes or removes and re-inserts map entries per frame (borrow instead; `src/ui/explorer.rs` ~224-231)
- [x] a long object list under one node is drawn with `ScrollArea::show_rows` (or an equivalent that lays out only visible rows)
- [x] all existing explorer tests pass unchanged
- [x] `explorer_10k` p95 ≤ 4 ms (baseline 20,5 ms); report before/after

## Artifacts

- brief (= plan): `.kanban/briefs/R-22.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-22-*.md`

## Log

- 2026-11-11 `1-requirement` — promoted from backlog Z-07/Z-08 after the perf baseline of 2026-11-11 showed the UI frames 1,5–5× over budget.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 12:15 kanban-flow: implement on local
- 2026-11-11 14:07 kanban-flow: implement on local
- 2026-11-11 14:12 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-11 overseer: local session never started (rc=1); back to implement (this run on sonnet).
- 2026-11-11 14:50 kanban-flow: implement on sonnet
- 2026-11-11 14:59 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 15:30 overseer: functional accept — explorer_10k p95 20,5 → 0,2 ms → 6-done
