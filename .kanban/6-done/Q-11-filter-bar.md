---
id: Q-11
title: Filter bar: chips with operator and value
type: build
complexity: standard
depends_on: [Q-08]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want my table filters as chips above the grid that I can edit, remove and apply, so that filtering is quick and visible.

## Scope

- new `src/ui/filter_bar.rs`, `src/ui/mod.rs` declaration

## Out of scope

- the app wiring (Q-24)

## Acceptance criteria

- [x] one chip per filter: column name, an operator combo (only the operators valid for its kind: Text Like/Equals/NotEquals/IsNull/IsNotNull; Number and Date Equals/NotEquals/AtLeast/AtMost/IsNull/IsNotNull; Bit and Other Equals/NotEquals/IsNull/IsNotNull), a value box (hidden for IsNull/IsNotNull), and an X button
- [x] Enter in a value box or the Apply button returns `Apply`; X returns `Remove(i)`; Clear returns `Clear`
- [x] `focus = Some(i)` gives chip `i`'s value box the keyboard focus that frame
- [x] the operator list per kind is a pure function, tested; drawing is exempt

## Artifacts

- brief (= plan): `.kanban/briefs/Q-11.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-11-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 00:30 kanban-flow: implement on local
- 2026-11-11 00:54 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — chips, per-kind operators pure + tested, focus, apply/remove/clear → 6-done
