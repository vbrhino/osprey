---
id: Z-06
title: Tab source enum
type: backlog
complexity: standard
depends_on: []
---

## Story

As the developer, I want a tab to say what it shows (`Free`, `Table`, `Key`, `Index`) in one field, so that engine-specific fields leave the generic Tab.

## Scope

- `Tab.table`/`key`/`index` → `source: TabSource`

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] no `tab.table`/`tab.key`/`tab.index` field access
- [ ] behaviour unchanged unless the story says otherwise; all tests green

## Log

- 2026-11-11 `1-requirement` — parked from the modularity/performance review of 2026-11-11; the owner decides.
