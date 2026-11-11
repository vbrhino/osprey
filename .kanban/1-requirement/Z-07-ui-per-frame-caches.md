---
id: Z-07
title: Trees and completion stop recomputing every frame
type: backlog
complexity: standard
depends_on: []
---

## Story

As a user with big schemas and keyspaces, I want the trees and completion to stay smooth, so that 10k tables or keys do not slow typing.

## Scope

- key tree children cached per prefix; explorer borrows instead of remove/insert and virtualizes long lists; completion runs only when text or cursor changed

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] `key_tree_10k` and `explorer_10k` in `perf_frames` (R-07) within budget
- [ ] behaviour unchanged unless the story says otherwise; all tests green

## Log

- 2026-11-11 `1-requirement` — parked from the modularity/performance review of 2026-11-11; the owner decides.
