---
id: Z-09
title: Visibility, typed errors, large futures
type: backlog
complexity: standard
depends_on: []
---

## Story

As the developer, I want `pub(crate)` where nothing outside uses an item, typed errors inside workers and boxed large futures, so that the crate's surface and stack use stay small.

## Scope

- `pub` → `pub(crate)` per `ui/*` group; `Result<_, String>` → thiserror inside workers; `Box::pin` the 17–28 KB futures in `db/worker.rs`; `model/cell.rs` → `db/cell.rs`

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] `cargo build --examples --tests` green
- [ ] `clippy::large_futures` clean
- [ ] behaviour unchanged unless the story says otherwise; all tests green

## Log

- 2026-11-11 `1-requirement` — parked from the modularity/performance review of 2026-11-11; the owner decides.
