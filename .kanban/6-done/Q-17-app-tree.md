---
id: Q-17
title: App: connections tree as the side panel
type: build
complexity: hard
depends_on: [Q-15, Q-16]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to switch between connections and databases from one tree, so that I never go through a connections dialog.

## Scope

- `src/ui/app/**`: left panel = `conn_tree::show_tree`, profile form as modal, tab dots, database selector in the bar

## Out of scope

- Redis (Q-23)

## Acceptance criteria

- [x] the connection manager window is gone; the left panel always shows the tree (also with no connection open)
- [x] tree actions: Connect opens the link; NewQuery opens a tab bound to the profile (connecting if needed); Edit/New/Duplicate open `ProfileForm`; Delete asks for confirmation and closes its link; Disconnect closes the link (all tested on the action handler)
- [x] `TreeAction::Explorer` goes to that profile's link (an OpenTable opens the table tab bound to that profile)
- [x] tab titles start with a dot in their profile's colour; a tab with no profile shows a weak dot
- [x] the connection bar's database becomes a ComboBox of that link's databases; choosing one sends `UseDatabase` on that link
- [x] Ctrl+T opens a new tab bound to the active tab's profile

## Artifacts

- brief (= plan): `.kanban/briefs/Q-17.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-17-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 04:47 kanban-flow: implement on local
- 2026-11-11 05:28 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-11 05:29 overseer: functional accept — manager window gone, tree actions per profile, coloured tab dots, DB combo per link, Ctrl+T bound → 6-done
