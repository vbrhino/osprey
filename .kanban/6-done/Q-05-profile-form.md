---
id: Q-05
title: Profile form: kind, colour, modal window
type: build
complexity: standard
depends_on: [Q-03, Q-04]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to pick the kind (SQL Server, Redis) and the pill colour of a profile in its form, so that each connection is recognisable at a glance.

## Scope

- `src/ui/profiles.rs`: `environment_color` palette, `profile_color`, `ProfileForm`, `FormAction`
- the existing `ProfileManager` uses `ProfileForm` for its edit form

## Out of scope

- the connections tree (Q-16) and removing the manager window (Q-17)
- connecting to Redis (Q-23)

## Acceptance criteria

- [x] `environment_color`: local `#8a8f98`, dev `#3fb950`, tst `#e3b341`, acc `#f0883e`, prod `#f85149`
- [x] `profile_color` returns the profile's colour when set, else the environment colour (tested both ways)
- [x] the form has a Kind selector (SQL Server / Redis); switching kind on a new profile changes a port still at the other kind's default (1433 ↔ 6379) and leaves a typed port alone (tested on the pure helper behind it)
- [x] the form has a colour picker with a `Default` button that clears the colour; the pill preview next to it shows the result
- [x] for Redis the labels read `Database index` and `User (ACL, optional)`; `Trust certificate` and `Encrypt` stay (they mean TLS)
- [x] Save validates as before; for Redis a database that is not empty or a number 0–15 is refused with a message (tested)

## Artifacts

- brief (= plan): `.kanban/briefs/Q-05.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-05-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 23:25 kanban-flow: implement on local
- 2026-11-11 00:27 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — env colours, override, kind port switch, Redis labels and index validation tested → 6-done
