---
id: Q-18
title: Redis: parse and quote command lines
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

As a user, I want to type Redis commands like in redis-cli, quotes included, so that keys with spaces work.

## Scope

- new `src/kv/mod.rs` (`pub mod command;`), `src/lib.rs` (`pub mod kv;`), new `src/kv/command.rs`

## Out of scope

- running commands (Q-21)

## Acceptance criteria

- [x] `parse_line("GET user:1")` → `["GET","user:1"]`; runs of whitespace split once; empty line → empty vec
- [x] double quotes keep spaces and read `\" \\ \n \t \xHH`; single quotes keep everything literal except `\'`
- [x] an unterminated quote, or a quote followed directly by a non-space, is an error
- [x] `quote_arg`: bare for `[A-Za-z0-9:_.-]+`, else double-quoted with escapes; `parse_line(quote_arg(x)) == [x]` for empty, spaces, quotes, backslashes, newline, non-ASCII (tested)

## Artifacts

- brief (= plan): `.kanban/briefs/Q-18.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-18-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 01:25 kanban-flow: implement on local
- 2026-11-11 01:38 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — parse/quote round-trip covered → 6-done
