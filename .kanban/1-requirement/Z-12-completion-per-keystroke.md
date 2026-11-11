---
id: Z-12
title: Completion runs only when text or cursor changed
type: backlog
complexity: standard
depends_on: []
---

## Story

As a user editing a long script against a big catalog, I want completion to cost nothing on frames where I did not type, so that typing stays instant.

## Scope

- `ui/complete.rs`, `ui/editor.rs`: tokens cached per text revision; completion recomputed only when text or cursor changed

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] a `perf_frames` scenario (5 000-line buffer, 20 000-object catalog, popup open) shows ≤ 3 ms per keystroke and ~0 ms on idle frames
- [ ] behaviour unchanged; all tests green

## Log

- 2026-11-11 `1-requirement` — split from Z-07 (trees promoted to R-21/R-22 after the perf baseline).
