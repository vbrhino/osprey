---
id: Z-05
title: Smaller App: per-link state on Link, ResultsView
type: backlog
complexity: standard
depends_on: []
---

## Story

As the developer, I want App's 60 fields grouped, so that each feature stops editing one god object.

## Scope

- SQL-only state (`favorites`, `catalog`) → `Link.sql: Option<SqlExtras>`; `databases`, `connect_error` → `Link`; `ResultsView` groups the results state; `apply_event` → `app/events.rs`; one card each

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] `App` has no `HashMap<i64, _>`
- [ ] `app.rs` under 600 lines, App under 45 fields
- [ ] behaviour unchanged unless the story says otherwise; all tests green

## Log

- 2026-11-11 `1-requirement` — parked from the modularity/performance review of 2026-11-11; the owner decides.
