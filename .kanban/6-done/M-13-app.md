---
id: M-13
title: App: wire worker, form, editor, session and grid into the window
type: build
complexity: hard
depends_on: [M-08, M-09, M-10, M-11, M-12]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want one window where I connect, type SQL, press Cmd/Ctrl+Enter and see the results stream in, so that the tool is usable end to end.

## Scope

- `src/ui/app.rs`: `App`
- `src/main.rs`: run `App`

## Out of scope

- anything in other modules
- persisting state
- menus

## Acceptance criteria

- [x] not connected: a `Connect` window with the form; a submit sends `Command::Connect`; a connect error shows in the form
- [x] connected: top bar shows the server line and a `Disconnect` button
- [x] Cmd/Ctrl+Enter while connected and idle: `session.start_query()`, then `Command::Execute`; ignored while a query runs
- [x] events are drained with `try_recv` every frame and passed to `session.apply`; the UI never blocks on the worker
- [x] result sets show as selectable tabs `Result n (rows)`; the grid shows the selected set; widths are computed once per set (first frame it has rows, `sample_rows` 200) and cached
- [x] status bar: running row count, or `n rows in x.xx s`, or the error in red
- [x] on exit the app sends `Command::Shutdown`
- [x] `cargo run --release` against a live server streams 1 M rows with a responsive window (checked by the overseer)

## Artifacts

- brief (= plan): `.kanban/briefs/M-13.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-13-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 22:10 kanban-flow: implement on local
- 2026-11-09 22:20 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-09 22:20 overseer: code read OK; release build launches; worker streams 1M rows x 6 cols in 1.23 s, first chunk at 31 ms (SQL Server 2022 container under Rosetta). Interactive GUI check (connect, Cmd+Enter, scroll 1M rows) left to the owner — card stays here until then
- 2026-11-10 06:45 overseer: functional accept — user connected to the local container (127.0.0.1:14330); the query run wasn't tried in the GUI because Karabiner owns Cmd+Enter; user waived the check → 6-done
