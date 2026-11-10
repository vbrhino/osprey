---
id: P-17
title: Quick object search (Ctrl+P)
type: build
complexity: standard
depends_on: [P-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user in a large database, I want to type a few letters and jump to a table, view or procedure, so that I never scroll a tree of hundreds of objects.

## Scope

- `src/ui/palette.rs`: `Palette`, `PaletteAction`, `rank`, tests

## Out of scope

- wiring (P-18)

## Acceptance criteria

- [x] `rank`: exact name (case-insensitive) first, then prefix, then word-start match (each query word matches the start of a `_`/camel-case part, in order: `ord li` → `order_lines`, `OrderLines`), then substring; ties by shorter name, then schema
- [x] the palette is a centered window with a search box (focused on open), up to 20 results showing kind icon, `schema.name`; Up/Down/Enter/Esc
- [x] Enter on a table or view → `SelectTop`; Shift+Enter → `Definition`; Ctrl+Enter → `InsertName("[s].[n]")`

## Artifacts

- brief (= plan): `.kanban/briefs/P-17.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-17-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 11:34 kanban-flow: implement on local
- 2026-11-10 13:02 kanban-flow: implement on local
- 2026-11-10 13:17 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — leaf module; ACs covered by its unit tests (431 green on build); visible behaviour re-checked with the app wiring cards → 6-done
