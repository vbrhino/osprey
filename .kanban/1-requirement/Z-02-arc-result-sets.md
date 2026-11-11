---
id: Z-02
title: Result sets shared, not cloned
type: backlog
complexity: standard
depends_on: []
---

## Story

As a user with million-row results, I want sort, export and pin to start instantly, so that the UI never stalls or doubles its memory.

## Scope

- `Tab.sets`/`pinned` hold `Arc<ResultSet>`; `Arc::make_mut` in `add_rows`; sort, export and pin take `Arc::clone`

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] no `ResultSet` clone outside tests and `make_mut`
- [ ] `clone_set_1m` in `perf_core` (R-04) drops from a full copy to < 2 ms
- [ ] behaviour unchanged unless the story says otherwise; all tests green

## Log

- 2026-11-11 `1-requirement` — parked from the modularity/performance review of 2026-11-11; the owner decides.
