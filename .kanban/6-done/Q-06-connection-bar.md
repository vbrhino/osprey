---
id: Q-06
title: Connection bar with a pill instead of the coloured bar
type: build
complexity: standard
depends_on: [Q-05]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a calm connection bar with a coloured environment pill, so that I see where I am without a flashing yellow band.

## Scope

- `src/ui/app/view.rs`: `show_connection` and its helpers

## Out of scope

- database selector per tab and tree (Q-17)

## Acceptance criteria

- [x] the bar uses the normal panel fill; it shows `pill(environment label, profile_color)`, the profile name, the database, a `READ ONLY` chip with the LOCK icon on read-only profiles, the confirm-writes toggle, the server version in weak text, Disconnect and a GEAR settings button
- [x] a production profile draws a 2 px line in its colour along the bottom of the bar; other environments do not
- [x] the bar text helpers that tests use keep their results, or their tests are updated to the new text with the same bug each catches

## Artifacts

- brief (= plan): `.kanban/briefs/Q-06.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-06-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 00:27 kanban-flow: implement on local
- 2026-11-11 01:00 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — pill, READ ONLY chip, prod line only on production → 6-done
