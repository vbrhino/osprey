---
id: Q-02
title: Theme: fonts, style, icons, pill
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

As a user, I want a calmer, friendlier dark look with real icons, so that the app is pleasant for daily work.

## Scope

- new `src/ui/icons.rs`, new `src/ui/theme.rs`, `src/ui/mod.rs` declarations
- `src/ui/app.rs`: `theme::install(&cc.egui_ctx)` in `App::new` (one line)

## Out of scope

- replacing the glyphs in the existing UI (Q-03)
- the connection bar (Q-06)

## Acceptance criteria

- [x] `fonts()` registers `assets/fonts/Inter-Regular.ttf` as the first proportional font, `JetBrainsMono-Regular.ttf` as the first monospace font, and `Phosphor.ttf` as a fallback in both (via `include_bytes!`)
- [x] a test fails when any `icons::ALL` glyph is not covered by the fonts of `fonts()` (check the font data, e.g. by laying out each icon in a `Context` set to `fonts()` and asserting no replacement glyph)
- [x] `apply_style`: dark visuals with panel fill near `#1e2026`, window fill near `#24272e`, extreme background near `#16181d`, 6 px corner radius on widgets and windows, item spacing at least 8×6, selection in the accent blue `#3d7eff` at reduced alpha
- [x] `pill(ui, text, color)` draws rounded (full radius) with a fill of `color` at ~35 % alpha over the panel, a 1 px stroke of `color`, and text that is light on dark colours
- [x] icons in `ALL`: STAR, PUSH_PIN, EXPORT, COPY, WARNING, DATABASE, TABLE, EYE, PLAY, STOP, FUNNEL, SORT_ASCENDING, SORT_DESCENDING, CARET_UP, CARET_DOWN, CARET_RIGHT, PLUGS, PLUGS_CONNECTED, LOCK, GEAR, KEY, FOLDER, CODE, X, PLUS, SPARKLE, ARROW_CLOCKWISE, MAGNIFYING_GLASS, TERMINAL_WINDOW, FLOW_ARROW, CHECK, HARD_DRIVES, CLOCK_COUNTER_CLOCKWISE, TRASH, PENCIL_SIMPLE, FUNCTION, LIST

## Artifacts

- brief (= plan): `.kanban/briefs/Q-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-02-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 22:09 kanban-flow: implement on local
- 2026-11-10 22:48 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — fonts order, glyph coverage test on font data, dark style, pill → 6-done
