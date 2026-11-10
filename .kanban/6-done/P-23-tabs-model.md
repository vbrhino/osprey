---
id: P-23
title: Editor tabs with their own results and pinned sets
type: build
complexity: hard
depends_on: [P-22, P-19, P-16]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want several editor tabs, each keeping its own results, and to pin a result set so the next run does not replace it, so that I compare and switch without re-running.

## Scope

- `src/ui/tabs.rs`: `Tab`, `Tabs`, tests

## Out of scope

- wiring (P-24)

## Acceptance criteria

- [x] `new(saved)` restores titles and SQL, at least one tab (`Query 1`)
- [x] `add` appends `Query N` (lowest free N) and selects it; `close` of the last tab leaves one empty tab; closing the running tab keeps `running` pointing at nothing (its results are dropped)
- [x] `start(query_id)` marks the active tab running and clears its sets and plans (not its pinned sets); `running(id)` returns that tab only for the current id; `finish` clears `running`
- [x] `pin(i)` copies set `i` of the active tab into `pinned` titled `Result i — HH:MM`; pinned sets survive later runs
- [x] `saved()` returns title + editor text per tab in order
- [x] the tab strip: click selects, `×` closes, `+` adds, double-click renames inline; the running tab shows a spinner

## Artifacts

- brief (= plan): `.kanban/briefs/P-23.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-23-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 16:42 kanban-flow: implement on local
- 2026-11-10 17:25 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 19:29 overseer: functional accept — tabs UI; unit tests green → 6-done
