---
id: R-01
title: Icons render from Phosphor, not from Inter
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

As a user, I want every icon to show its real glyph, so that the gear, carets, folder and database icons are not random letters.

## Scope

- `src/ui/theme.rs`: font order in `fonts()` and its tests

## Out of scope

- the icon set itself
- any other style change

## Acceptance criteria

- [x] `fonts()` lists `Phosphor` first in both the proportional and the monospace family, followed by Inter / JetBrains Mono
- [x] a test that fails on the current order: for every glyph in `icons::ALL`, the first font of each family whose data covers the codepoint is Phosphor (read the cmap of the embedded font bytes, e.g. with `ab_glyph`/`skrifa` as egui uses them, or `epaint` APIs — whatever is already in the dependency tree)
- [x] text still renders in Inter: a test lays out `"Run"` with `fonts()` and finds no replacement glyph

## Artifacts

- brief (= plan): `.kanban/briefs/R-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-01-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 09:38 kanban-flow: implement on local
- 2026-11-11 09:44 kanban-flow: implement on local
- 2026-11-11 09:57 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
- 2026-11-11 overseer: block accepted (Phosphor maps a–z); Phosphor.ttf subset to the private-use range; steered back.
- 2026-11-11 11:11 kanban-flow: implement on local
- 2026-11-11 11:16 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 13:06 overseer: functional accept — UAT screenshots show gear, folder, lock, pin, star glyphs; text intact (Phosphor subset) → 6-done
