---
id: Y-14
title: Per-app file dialog seam: transfer tests no longer share a static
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

As the maintainer, I want the transfer tests to be independent, so that a parallel test run is reliable.

## Scope

- closure-based dialog seam per App
- statics removed from the transfer tests

## Out of scope

- any user-visible change

## Acceptance criteria

- [x] `cargo test --lib -- --include-ignored tests::transfer` with live SQL env passes 5 times in a row in parallel (default threads)
- [x] no `static` path slot remains in src/ui/app/tests/transfer.rs

## Artifacts

- brief (= plan): `.kanban/briefs/Y-14.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-14-*.md`

## Log

- 2026-11-13 `1-requirement` — functional review Y-12 2026-11-13: transfer tests race on a shared static dialog path.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 18:18 kanban-flow: implement on sonnet
- 2026-11-13 18:20 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-13 18:25 overseer: functional accept — functional accept: closure dialog seam per App, statics gone; transfer tests 5x green in parallel. → 6-done
