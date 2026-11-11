---
id: Z-13
title: History rows cut long queries before the time label
type: backlog
complexity: mechanical
depends_on: []
---

## Story

As a user, I want a long query in the History panel to end in `…` before its time and row count, so that the text does not run into them.

## Scope

- `ui/history.rs`: the query text gets the width left of the right-aligned labels and is truncated there

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] a UAT screenshot of a history row with a long query shows no overlap; the full query is in the hover text

## Log

- 2026-11-11 `1-requirement` — seen in the UAT screenshot `a_read_only_production_profile_refuses_a_delete/04-delete-refused.png`.
