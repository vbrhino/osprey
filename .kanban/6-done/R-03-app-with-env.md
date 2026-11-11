---
id: R-03
title: Test seam: App::with_env
type: build
complexity: standard
tier: sonnet
depends_on: [R-02]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a tester, I want to start the real app on a store and keychain of my choosing, so that UI tests never touch the user's store or OS keychain.

## Scope

- `src/ui/app.rs`: `Keychain` public with public fields, `App::with_env`, `App::new` delegates to it

## Out of scope

- UAT tests (R-08)
- any behaviour change

## Acceptance criteria

- [x] `pub struct Keychain` with the three public `fn` fields of the architecture; `Default` is the OS keychain as today
- [x] `pub fn with_env(ctx: &egui::Context, store: Store, keychain: Keychain) -> App` installs the theme, spawns the same threads `App::new` spawns (repaint on `ctx`), uses `store` and `keychain`
- [x] `App::new(cc)` is `with_env(&cc.egui_ctx, <default store>, Keychain::default())` plus today's handling of a store that fails to open (keep that path; `with_env` takes an opened `Store`)
- [x] a test (egui_kittest `Harness::builder().build_eframe(|cc| App::with_env(&cc.egui_ctx, Store::open_in_memory()?, keychain))`) with a keychain whose functions panic shows the startup screen (a `Run` button exists) without calling the keychain

## Artifacts

- brief (= plan): `.kanban/briefs/R-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-03-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 10:06 kanban-flow: implement on local
- 2026-11-11 10:13 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-11 overseer: local session never started (rc=1); on the critical path, pinned to sonnet; back to 4-implement.
- 2026-11-11 11:11 kanban-flow: implement on sonnet
- 2026-11-11 11:15 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 13:06 overseer: functional accept — UAT runs on with_env: temp store, no keychain → 6-done
