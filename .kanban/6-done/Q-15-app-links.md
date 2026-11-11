---
id: Q-15
title: App: several open connections, routed by tab
type: build
complexity: hard
depends_on: [Q-13, Q-14]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to keep several connections open and switch between them by switching tabs, so that I move between databases without reconnecting.

## Scope

- `src/ui/app.rs` + `src/ui/app/**`: `links: Vec<Link>` keyed by profile id, active link = active tab's

## Out of scope

- the tree UI (Q-16, Q-17)
- Redis (Q-23)

## Acceptance criteria

- [x] connecting profile B while A is open keeps A open; each has its own worker (tests spawn fakes through an injected spawner `Box<dyn FnMut() -> WorkerHandle>` in `with_worker`)
- [x] `drain_events` drains every link; rows of B's query land in B's tab while A's query runs (tested)
- [x] the connection bar, history, favorites, confirm-writes, catalog, completion, palette and AI context follow the active tab's link (tested: switching tabs switches the history list)
- [x] Run in a tab bound to a profile that is not open connects it first and runs when `Connected` arrives (tested)
- [x] the confirm and override dialogs remember the profile id and send to that link only (tested: switching tabs while the dialog is open still sends to the original link)
- [x] Disconnect closes only the active link; its tabs keep their results (`Tabs::disconnected`)
- [x] on exit every link's worker is shut down

## Artifacts

- brief (= plan): `.kanban/briefs/Q-15.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-15-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 02:45 kanban-flow: implement on local
- 2026-11-11 03:10 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-11 overseer: steered back to 4-implement; implementation committed, 5 tests and 4 clippy findings open (see brief, round 2).
- 2026-11-11 03:39 kanban-flow: implement on local
- 2026-11-11 04:47 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-11 05:29 overseer: functional accept — links per profile, events drained per link, dialogs keep their profile, held run connects first, exit ends every worker; 808 unit + 43 live green → 6-done
