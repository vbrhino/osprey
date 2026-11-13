---
id: Y-09
title: Crash log and the Ctrl+A crash
type: build
complexity: standard
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want the app not to die on Ctrl+A, and a crash to leave a log, so that problems can be fixed.

## Scope

- panic hook writing crash.log in the data dir
- Ctrl+A in every focus state reproduced under kittest
- cause of any panic fixed

## Out of scope

- keyboard-layout remapping
- a quit shortcut

## Acceptance criteria

- [x] test: a panic on a thread appends message, location and backtrace to crash.log in the data dir (temp dir in the test)
- [x] kittest: Ctrl+A in each focus state listed in the brief leaves the app running
- [x] report names the panic found and its cause, or states that none reproduced

## Artifacts

- brief (= plan): `.kanban/briefs/Y-09.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-09-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13 (WSL): Ctrl+A closes the app; clipped headers; long index names; row select/copy; ES hits without visible match.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 12:57 kanban-flow: implement on sonnet
- 2026-11-13 13:01 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-13 overseer: worker died without output after 4 min (no edits); worktree reset, back to 3-review-plan for a retry.
- 2026-11-13 13:05 kanban-flow: implement on sonnet
- 2026-11-13 13:34 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-13 overseer: session hit the 25-min timeout (escalation died at once); WIP committed on kanban/Y-09, back to 3-review-plan, rerun with KANBAN_TIMEOUT_MIN=60.
- 2026-11-13 16:20 kanban-flow: implement on sonnet
- 2026-11-13 16:25 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-13 overseer: worker start died (rc=1, kanban-run die path); work kept on kanban/Y-09, back to 3-review-plan.
- 2026-11-13 17:13 kanban-flow: implement on sonnet
- 2026-11-13 17:16 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-13 overseer: agent start timed out (Mac load 260 from leaked ce-devbox-hub test shells, now fixed); back to 3-review-plan.
- 2026-11-13 17:43 kanban-flow: implement on sonnet
- 2026-11-13 17:45 kanban-flow: STOPPED for the overseer: verify red after merge
- 2026-11-13 18:25 overseer: functional accept — functional accept: panic hook writes crash.log (time, version, message, location, backtrace) in the data dir; Ctrl+A in 8 focus states incl. AZERTY physical key under kittest: no panic, no close request. WSL cause unconfirmed: owner sends crash.log if it recurs. Merge fix cfde851 (PasswordPrompt::new arity after Y-11). → 6-done
