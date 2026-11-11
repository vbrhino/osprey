---
id: R-06
title: Accessible names for icon-only buttons
type: build
complexity: standard
depends_on: [R-01, R-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a screen-reader user and as a UI test, I want every icon-only button to have a name, so that it can be found and understood.

## Scope

- `src/ui/theme.rs`: `icon_button`
- every icon-only button in `src/ui` uses it (tabs close, filter chip close, result tab close, pin, settings, star toggles, …)

## Out of scope

- buttons that already show text
- visual changes

## Acceptance criteria

- [x] `icon_button(ui, icon, name)` shows only the glyph, sets the accessible label to `name` (`Response::widget_info`) and `name` as hover text
- [x] names: close tab `Close tab`, close result `Close result`, filter chip mark `Remove filter`, pin `Pin result`, settings `Settings`; others: a short verb phrase
- [x] a test walks the AccessKit tree of the app (egui_kittest harness on `App::with_env` with a tab showing a result set) and finds no `Button` whose label is only private-use characters (U+E000–U+F8FF)
- [x] `Settings` is found by `get_by_label("Settings")` and opens the settings window

## Artifacts

- brief (= plan): `.kanban/briefs/R-06.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-06-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 11:16 kanban-flow: implement on local
- 2026-11-11 11:45 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-11 13:06 overseer: functional accept — UAT clicks named icon buttons → 6-done
