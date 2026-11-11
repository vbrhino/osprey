---
id: Q-14
title: Tabs bound to a profile; running per connection
type: build
complexity: standard
depends_on: [Q-04, Q-10]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want every query tab to belong to one connection and to run alongside tabs of other connections, so that I can work on two servers at once.

## Scope

- `src/ui/tabs.rs`: `Tab.profile_id`, `Tab.key`, `add_for`, `open_key`, `open_table(profile_id, ..)`, `start/running/finish/disconnected` per profile
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- the app routing (Q-15)

## Acceptance criteria

- [x] `add_for(Some(p))` adds an active tab bound to `p`; `saved()`/`new(saved)` round-trip `profile_id`
- [x] two profiles can each have a running tab at once; `running(p, q)` finds only the tab of that pair; `finish(p)` ends only that profile's run
- [x] `start(p, q)` on a tab bound to another profile is refused (returns false; tested) — signature `pub fn start(&mut self, profile_id: i64, query_id: u64) -> bool`
- [x] `open_table(p, ..)` and `open_key(p, key)` reuse only a tab of the same profile (same table on two profiles = two tabs)
- [x] `disconnected(p)` ends p's running tab with status Failed("disconnected") and keeps results

## Artifacts

- brief (= plan): `.kanban/briefs/Q-14.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-14-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 01:00 kanban-flow: implement on local
- 2026-11-11 01:33 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — tabs bound per profile; cross-profile start refused; per-profile reuse → 6-done
