---
id: U-05
title: Typing in a 50 000-line script stays under 16 ms
type: build
complexity: standard
depends_on: []
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user with a huge script open, I want typing to stay instant, so that a big file does not make the editor sluggish.

## Scope

- `src/ui/editor.rs` / highlighting: on a keystroke, re-lex and lay out only what changed or what is visible; reuse the cached galley/rows for the rest

## Out of scope

- other editor features

## Acceptance criteria

- [ ] `editor_type_50k` in `examples/perf_frames.rs` p95 ≤ 16 ms (today 79 ms)
- [ ] `editor_type_5k` and `editor_scroll_50k` stay within budget
- [ ] highlighting stays correct after an edit that opens or closes a block comment (test)

## Artifacts

- brief (= plan): `.kanban/briefs/U-05.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/U-05-*.md`

## Log

- 2026-11-12 `1-requirement` — from the overseer's review of 2026-11-12 (UAT screenshot, perf suite).
- 2026-11-12 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-12 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 11:28 kanban-flow: implement on sonnet
- 2026-11-12 11:37 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
