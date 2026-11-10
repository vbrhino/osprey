---
id: P-24
title: App: tabs own the results; restore tabs on start
type: build
complexity: hard
depends_on: [P-21, P-23]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want tabs in the editor area, results that stay with their tab, pinned sets, and my tabs back after a restart.

## Scope

- `src/ui/app.rs`: tabs wiring, tests
- `src/ui/session.rs`: remove `sets`; `Rows` only adds to the running row count; `ResultStarted` no-op for the session

## Out of scope

- anything else in session.rs

## Acceptance criteria

- [x] `Rows`/`ResultStarted` go to `tabs.running(query_id)`; a tab that is gone drops them; an `append` `CapacityError` fails the query in that tab (`result too large`)
- [x] the session keeps `query_id`, `status`, `server`, `context`; the status line shows the running tab's status
- [x] each tab shows its own result tabs, plan tab and pinned sets (pinned as extra result tabs with a 📌 and a close button)
- [x] a `Definition` answer opens in a new tab titled after the object
- [x] tabs are saved (`save_tabs`) on exit and every 30 s when changed; restored on start
- [x] a run is refused while another tab runs (status: `another query is running`)

## Artifacts

- brief (= plan): `.kanban/briefs/P-24.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-24-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 18:37 kanban-flow: implement on local
- 2026-11-10 19:28 kanban-flow: STOPPED for the overseer: no convergence after 3 rounds (code-guidelines test-coverage)
- 2026-11-10 19:29 overseer: back to 4-implement; final round: tab id in ui/tabs.rs allowed, CapacityError seam; rest overruled
- 2026-11-10 19:29 kanban-flow: implement on local
- 2026-11-10 19:43 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 20:24 overseer: functional accept — tab id fix in round 1; 611 unit + 43/43 live green → 6-done
