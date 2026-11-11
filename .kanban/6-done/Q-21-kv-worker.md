---
id: Q-21
title: Redis worker thread
type: build
complexity: hard
depends_on: [Q-19, Q-20]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want Redis commands to run on their own thread with the same events as SQL, so that the window never blocks and results land in the tab.

## Scope

- new `src/kv/protocol.rs`, `src/kv/worker.rs`; `src/db/protocol.rs`: `Event::KeysScanned`, `Event::ScanFailed`
- new `tests/live_redis.rs`

## Out of scope

- UI (Q-22, Q-23)

## Acceptance criteria

- [x] `KvConfig::from_conn`: database empty → 0, a number 0–15 → that db, else Err; `url()` is `redis://` or `rediss://` (tls) with user and password percent-encoded, `#insecure` when insecure; `Debug` never prints the password (tested)
- [x] Connect → `Connected { server: "Redis <version>" }` (from `INFO server`) and `ContextChanged(DbKey { server_name: "redis://host:port", database: "<db>" })`; failure → `ConnectFailed`
- [x] Execute runs each non-empty line: parse error or read-only refusal → `QueryFailed` and the rest is skipped; else `ResultStarted`/`Rows` (shaped) per line and one `QueryDone` with the total rows; a server error reply → `QueryFailed` with its text
- [x] `allow_write: true` skips the read-only check for that one Execute; `SELECT n` updates the context
- [x] Scan: `SCAN` with `MATCH <escaped prefix>*` and `COUNT 1000` until 10 000 keys or cursor 0, `TYPE` per key pipelined, → `KeysScanned { keys sorted, complete: cursor reached 0 }`; failure → `ScanFailed`
- [x] the cancel flag is checked between lines; read timeout 30 s on the connection
- [x] live tests (16379): connect, GET/HGETALL shaped, read-only refuses SET and the key is unchanged, override allows one SET, scan of a prefix with 3 keys returns them with types

## Artifacts

- brief (= plan): `.kanban/briefs/Q-21.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-21-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 03:39 kanban-flow: implement on local
- 2026-11-11 04:42 kanban-flow: STOPPED for the overseer: no convergence after 3 rounds (test-coverage)
- 2026-11-11 overseer: steered one more round: NOAUTH live test + doc comment (test-coverage r3).
- 2026-11-11 05:28 kanban-flow: implement on local
- 2026-11-11 05:33 kanban-flow: STOPPED for the overseer: verify red after merge
- 2026-11-11 05:35 overseer: functional accept — gate per line on read-only unless allow_write; NOAUTH covered; merge integration (missing match arm after Q-15) fixed by overseer; 16/16 live Redis → 6-done
