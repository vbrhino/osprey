---
id: P-33
title: Fix: Actual Explain returns no plan
type: build
complexity: standard
depends_on: [P-06]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want Explain (actual) to show the plan of the statements that ran, so that I can see where the time went.

## Scope

- `src/db/worker.rs`: the `Plans::Actual` path (`SET STATISTICS XML ON` … `OFF`). The run streams its result sets and ends `done`, but no `Plan` event arrives; the estimated path works.

## Out of scope

- the estimated path, the plan parser, the UI

## Acceptance criteria

- [x] live `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement` passes
- [x] live `a_plan_with_a_failing_batch_still_turns_its_request_off` passes for `actual = true` and `false`
- [x] the full live suite on 127.0.0.1:14330 is green

## Artifacts

## Log

- 2026-11-10 overseer: found in the functional review of P-06 (live suite on build `ca39103`).
- 2026-11-10 16:19 kanban-flow: implement on local
- 2026-11-10 16:40 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
- 2026-11-10 16:42 overseer: diagnosis verified (no actual plan for a constant SELECT); option 1 approved, back to 4-implement
- 2026-11-10 17:11 kanban-flow: implement on local
- 2026-11-10 17:42 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 19:29 overseer: functional accept — live 43/43 on 14330; actual plans arrive for planned statements → 6-done
