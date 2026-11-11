---
id: R-12
title: Backend verbs; a misrouted command fails the tab
type: build
complexity: standard
tier: sonnet
depends_on: [R-11]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a command my connection cannot run to fail visibly, so that a tab never hangs on Running.

## Scope

- `src/ui/link.rs`: `Backend::{kind, events, cancel_flag, connect, execute, disconnect, shutdown}`, `Unsupported`
- `src/ui/app/connection.rs`, `src/ui/app/run.rs`, `src/ui/app.rs` (`on_exit`): use the verbs; `misrouted` deleted

## Out of scope

- the Elastic variant (R-18)

## Acceptance criteria

- [x] `open_connection`, `send_run`, `disconnect_link` and `on_exit` contain no `match` on `Backend`/`Kind`
- [x] `Backend::connect(cfg)` builds the engine's config; for Redis a bad database index becomes the engine's `ConnectFailed` (as today, tested)
- [x] every former `misrouted(..)` call site fails the tab (or the request) with `Unsupported("<what> is not available on <Kind::display>")` shown in the tab status; tested for Explain on a Redis tab
- [x] `grep -rn misrouted src` is empty; all other tests unchanged

## Artifacts

- brief (= plan): `.kanban/briefs/R-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-12-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 overseer: tier pinned to sonnet (owner: Claude takes what the local model is not expected to do).
- 2026-11-11 14:50 kanban-flow: implement on sonnet
- 2026-11-11 15:00 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-11 overseer: the red verify was the shared target dir (.cargo/config.toml, removed from the repo); green in its own target (915). Back to implement for the report + reviews.
- 2026-11-11 15:01 kanban-flow: implement on sonnet
- 2026-11-11 15:05 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 15:30 overseer: functional accept — misrouted gone, verbs on Backend; red verify was the shared target dir → 6-done
