---
id: Z-15
title: Row cap per result set (owner decision)
type: backlog
complexity: standard
depends_on: []
---

## Story

As a user who runs `SELECT *` on a huge table, I want the app to stop at a set number of rows, so that it never fills the machine's memory.

## Scope

- setting `max_rows` (proposed default 1 000 000, 0 = off); at the cap the link's cancel flag is raised, rows kept, the tab ends `Done` with "stopped at N rows (limit)"

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] limit 10 on a faked 25-row stream leaves 10 rows and that status; the link's cancel flag is set
- [ ] limit 0 streams everything; the setting survives a restart

## Log

- 2026-11-11 `1-requirement` — proposed by the Fable review of the Z backlog; changes default behaviour, so the owner decides first.
