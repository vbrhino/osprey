---
id: R-10
title: engine::Kind with caps and the read-only classifier
type: build
complexity: standard
depends_on: [R-06]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the developer, I want every engine difference answered by the engine kind, so that adding an engine is a compiler-guided change instead of a hunt for `is_kv` branches.

## Scope

- new `src/engine/mod.rs` (+ `pub mod engine;` in `lib.rs`)
- `store/profiles.rs` re-exports `Kind`
- `ui/run_gate.rs`: `decide(kind, …)` replaces `decide` and `decide_kv`; its callers

## Out of scope

- replacing `is_kv` call sites (R-11)
- the Elastic variant (R-18)
- Backend changes (R-12)

## Acceptance criteria

- [x] `engine::Kind { Mssql, Redis }` with `ALL`, `label`, `parse`, `display`, `caps`, `default_port`, `check_read_only` as in the architecture (Elastic comes in R-18); `store::profiles::Kind` is a re-export, every existing use compiles unchanged
- [x] `caps()`: Mssql all true; Redis all false (table tested)
- [x] `check_read_only`: Mssql = `sql::readonly::check_read_only`; Redis = every non-empty line parsed with `kv::command::parse_line` and checked with `kv::readonly::check_read_only`, a parse error counts as a write
- [x] `run_gate::decide(kind, script, read_only, override_on, confirm_writes)`; `decide_kv` is gone; the existing `decide`/`decide_kv` tests pass on the new signature
- [x] the profile form's port default uses `Kind::default_port` (no `Kind::` match left in `ui/profiles.rs` for ports)

## Artifacts

- brief (= plan): `.kanban/briefs/R-10.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-10-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 12:07 kanban-flow: implement on local
- 2026-11-11 12:31 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-11 13:06 overseer: functional accept — Kind in engine, decide(kind, …), decide_kv gone → 6-done
