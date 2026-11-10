---
id: P-27
title: AI runner: the configured command on its own thread
type: build
complexity: hard
depends_on: [P-28]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want the app to run my AI command (e.g. `claude -p` or `qwen`) with the prompt on stdin and show its answer as it streams, so that any AI setup works and the UI never waits.

## Scope

- `src/ai/runner.rs`: `AiCommand`, `AiEvent`, `AiHandle`, `spawn`, tests

## Out of scope

- choosing the provider (the app)

## Acceptance criteria

- [x] the program is spawned directly with its args (`std::process::Command`, never through a shell); stdin gets the prompt then closes; stdout is read in chunks and sent as `Chunk` (UTF-8, split chunks re-joined at char boundaries)
- [x] exit 0 → `Done`; non-zero → `Failed` with the last 20 stderr lines; spawn error (e.g. not found) → `Failed("cannot start <program>: <error>")`
- [x] no output for 300 s → the process is killed and `Failed("timeout")`
- [x] `Cancel` kills the running process; its later output is not sent; `Failed("cancelled")`
- [x] a new `Run` while one runs cancels the old one first
- [x] tests use `sh -c` / `printf` / `cat` programs from the test (Unix only, `#[cfg(unix)]`): echo of stdin, non-zero exit with stderr, cancel of `sleep 30` within 1 s, chunk order

## Artifacts

- brief (= plan): `.kanban/briefs/P-27.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-27-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 13:59 kanban-flow: implement on local
- 2026-11-10 14:24 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — program spawned directly (Command::new + args, no shell), prompt on stdin; unit tests green → 6-done
