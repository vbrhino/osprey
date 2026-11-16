---
id: Y-29
title: Preferences menu: tree options and text size
type: build
complexity: standard
depends_on: [Y-28]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a Preferences menu next to File with the tree options and the text size, so that I set up Osprey my way in one place and keep it across restarts.

## Scope

- menu `Preferences` right of `File`: `Tree` ▸ `Grouped view` / `Filtered view` (Y-25 setting), `Sticky path`, `Row counts`, `Recent` (checkboxes); `Text size` ▸ `Compact` / `Normal` / `Big`; separator; `All settings…` opens the existing Settings window
- every choice applies at once and is saved in `app_settings`

## Out of scope

- a separate preferences window
- themes/colours

## Acceptance criteria

- [x] store test: each preference round-trips; missing values read the defaults (grouped, sticky on, row counts on, recent on, normal)
- [x] kittest: `Preferences` ▸ `Tree` ▸ `Filtered view` switches every tree, the same as the context menu (one setting, both places show it checked)
- [x] kittest: `Row counts` off → no count text at table rows; `Recent` off → no `Recent` branch; `Sticky path` off → no bar
- [x] kittest: `Text size` ▸ `Big` makes the body and monospace text larger and `Compact` smaller and tighter (item spacing and indent), and tree rows still line up with the virtualisation (a long list scrolls to its last row)
- [x] app test: a restart (new App on the same store) comes up with the saved choices
- [x] `All settings…` opens the same window the gear button opens

## Artifacts

- brief (= plan): `.kanban/briefs/Y-29.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-29-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "naast 'File' ook Preferences: 'Table -> View Options', 'Font -> Compact/Normal/Big', en nadenken over customization"; owner picked from the proposals: number format, date + NULL, editor settings, prod read-only by default, reconnect at start.
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 19:26 kanban-flow: implement on local
- 2026-11-16 19:58 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-16 20:38 overseer: functional accept — functional accept: Preferences menu (Tree view/sticky/row counts/recent, Text size Compact/Normal/Big, All settings…) shares settings with the context menu, survives a restart, presets keep virtualised rows aligned; 1711 unit green. → 6-done
