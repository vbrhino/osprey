---
id: P-10
title: App: override toggle, confirm before write, cancel
type: build
complexity: hard
depends_on: [P-05, P-09, P-02]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want an `Allow writes for next run` toggle on read-only connections, a confirmation before writes on databases that ask for it, and a Cancel button for a running query, so that I stay safe without losing control.

## Scope

- `src/ui/app.rs`: toggle, dialog flow, confirm-writes default and toggle in the connection bar, Cancel button and Esc, tests

## Out of scope

- the explorer's confirm toggle (P-18)

## Acceptance criteria

- [x] the editor bar of a read-only connection shows the toggle; it resets after the next run is sent or cancelled in the dialog
- [x] a run goes through `decide`; `Confirm` opens `ConfirmDialog`; confirm sends `Execute` with the decided `allow_write` (true for `Override`), cancel sends nothing; history records only sent runs
- [x] on `ContextChanged` to a key with no stored setting while the connected profile is `Acceptance` or `Production`: `set_confirm_writes(key, true)`; otherwise nothing is stored (unset = off)
- [x] the connection bar shows `Confirm writes: on/off` for the current database and toggles it
- [x] while a query runs: a `Cancel` button and Esc set `worker.cancel`; the status shows `cancelling…` until the worker answers
- [x] tests on test channels: override flow sends `allow_write: true` once; confirm-writes flow sends nothing on cancel; the acc/prod default is stored only when unset

## Artifacts

- brief (= plan): `.kanban/briefs/P-10.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-10-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 12:34 kanban-flow: implement on local
- 2026-11-10 13:00 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional held for a GUI check of override/confirm/cancel
- 2026-11-10 15:59 overseer: functional accept — user waived the GUI check; unit tests + live override/cancel tests green → 6-done
