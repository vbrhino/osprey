---
id: Q-19
title: Redis: read-only allow list
type: build
complexity: standard
depends_on: [Q-18]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user on a read-only Redis profile, I want the app to refuse every command that can change data, so that I can browse production caches safely, whatever the user's rights.

## Scope

- new `src/kv/readonly.rs`, `src/kv/mod.rs`

## Out of scope

- applying it on the worker (Q-21)

## Acceptance criteria

- [x] allowed (case-insensitive): GET MGET STRLEN GETRANGE EXISTS TYPE TTL PTTL EXPIRETIME PEXPIRETIME DUMP RANDOMKEY DBSIZE SCAN HGET HMGET HGETALL HKEYS HVALS HLEN HEXISTS HSTRLEN HSCAN HRANDFIELD LRANGE LLEN LINDEX LPOS SMEMBERS SISMEMBER SMISMEMBER SCARD SSCAN SRANDMEMBER SINTER SUNION SDIFF SINTERCARD ZRANGE ZRANGEBYSCORE ZREVRANGE ZREVRANGEBYSCORE ZRANGEBYLEX ZREVRANGEBYLEX ZSCORE ZMSCORE ZRANK ZREVRANK ZCARD ZCOUNT ZLEXCOUNT ZSCAN ZRANDMEMBER ZINTER ZUNION ZDIFF XRANGE XREVRANGE XLEN XPENDING BITCOUNT BITPOS GETBIT LCS SORT_RO GEOPOS GEODIST GEOHASH GEOSEARCH PING ECHO TIME LASTSAVE INFO SELECT; `OBJECT ENCODING|FREQ|IDLETIME|REFCOUNT`, `MEMORY USAGE`, `XINFO STREAM|GROUPS|CONSUMERS`, `CLIENT INFO|LIST|GETNAME|ID`, `CONFIG GET`, `COMMAND COUNT|INFO|DOCS`, `SLOWLOG GET|LEN`
- [x] refused with a reason naming the command: everything else, explicitly tested: SET DEL GETDEL GETEX SORT (even without STORE) XREADGROUP BLPOP BRPOP BZPOPMIN EVAL EVAL_RO EVALSHA FCALL FCALL_RO PUBLISH PFCOUNT KEYS MULTI EXEC WATCH MONITOR SUBSCRIBE FLUSHALL `CLIENT KILL` `CONFIG SET` `OBJECT HELP` `ZRANGESTORE` `GEOSEARCHSTORE` `SINTERSTORE`, and an empty command
- [x] a subcommand form without its subcommand (`CONFIG`, `CLIENT`) is refused
- [x] every allowed command and every listed refusal is in a table-driven test; a mutation that drops any one entry from the allow list fails a test

## Artifacts

- brief (= plan): `.kanban/briefs/Q-19.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-19-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 01:38 kanban-flow: implement on local
- 2026-11-11 02:04 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:41 overseer: functional accept — allow list matches design, fail-closed, binary_search on sorted tables; empty command refused → 6-done
