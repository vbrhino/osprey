---
id: Z-04
title: Neutral home for Event, Item, Refused and the thread handle
type: backlog
complexity: standard
depends_on: []
---

## Story

As the developer, I want engines to depend on `engine::*`, not on the SQL modules, so that each engine stands alone.

## Scope

- move `Event`, `Item`, `Refused` to `src/engine/` with re-exports; generic `engine::Handle<C>` and one `Uplink`

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] `grep 'crate::db\|crate::sql' src/kv src/es` is empty
- [ ] one `Uplink` in the crate
- [ ] behaviour unchanged unless the story says otherwise; all tests green

## Log

- 2026-11-11 `1-requirement` — parked from the modularity/performance review of 2026-11-11; the owner decides.
