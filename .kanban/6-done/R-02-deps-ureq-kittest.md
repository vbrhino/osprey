---
id: R-02
title: Pin ureq and egui_kittest
type: build
complexity: mechanical
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the developer, I want the HTTP client and the UI test harness pinned, so that the Elasticsearch, UAT and perf cards build on them.

## Scope

- `Cargo.toml` (+ `Cargo.lock`)

## Out of scope

- any code

## Acceptance criteria

- [x] `[dependencies]` gains exactly `ureq = { version = "=3.4.3", default-features = false, features = ["rustls"] }`
- [x] a new `[dev-dependencies]` section holds exactly `egui_kittest = { version = "=0.37.0", features = ["eframe", "snapshot", "wgpu"] }`
- [x] `cargo build`, clippy, fmt and `cargo test -q` green; `cargo tree -d -e normal | grep -i rustls` shows one rustls version (paste it in the report)

## Artifacts

- brief (= plan): `.kanban/briefs/R-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-02-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 09:38 kanban-flow: implement on local
- 2026-11-11 09:44 kanban-flow: implement on local
- 2026-11-11 10:06 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 11:11 overseer: functional accept — one rustls; kittest dev-dep usable from examples and tests → 6-done
