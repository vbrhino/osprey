# Review brief Q-19 — facet: test-coverage

You review ONE facet of card Q-19. You do not fix anything; you do not commit.

## The card
## Story

As a user on a read-only Redis profile, I want the app to refuse every command that can change data, so that I can browse production caches safely, whatever the user's rights.

## Scope

- new `src/kv/readonly.rs`, `src/kv/mod.rs`

## Out of scope

- applying it on the worker (Q-21)

## Acceptance criteria

- [ ] allowed (case-insensitive): GET MGET STRLEN GETRANGE EXISTS TYPE TTL PTTL EXPIRETIME PEXPIRETIME DUMP RANDOMKEY DBSIZE SCAN HGET HMGET HGETALL HKEYS HVALS HLEN HEXISTS HSTRLEN HSCAN HRANDFIELD LRANGE LLEN LINDEX LPOS SMEMBERS SISMEMBER SMISMEMBER SCARD SSCAN SRANDMEMBER SINTER SUNION SDIFF SINTERCARD ZRANGE ZRANGEBYSCORE ZREVRANGE ZREVRANGEBYSCORE ZRANGEBYLEX ZREVRANGEBYLEX ZSCORE ZMSCORE ZRANK ZREVRANK ZCARD ZCOUNT ZLEXCOUNT ZSCAN ZRANDMEMBER ZINTER ZUNION ZDIFF XRANGE XREVRANGE XLEN XPENDING BITCOUNT BITPOS GETBIT LCS SORT_RO GEOPOS GEODIST GEOHASH GEOSEARCH PING ECHO TIME LASTSAVE INFO SELECT; `OBJECT ENCODING|FREQ|IDLETIME|REFCOUNT`, `MEMORY USAGE`, `XINFO STREAM|GROUPS|CONSUMERS`, `CLIENT INFO|LIST|GETNAME|ID`, `CONFIG GET`, `COMMAND COUNT|INFO|DOCS`, `SLOWLOG GET|LEN`
- [ ] refused with a reason naming the command: everything else, explicitly tested: SET DEL GETDEL GETEX SORT (even without STORE) XREADGROUP BLPOP BRPOP BZPOPMIN EVAL EVAL_RO EVALSHA FCALL FCALL_RO PUBLISH PFCOUNT KEYS MULTI EXEC WATCH MONITOR SUBSCRIBE FLUSHALL `CLIENT KILL` `CONFIG SET` `OBJECT HELP` `ZRANGESTORE` `GEOSEARCHSTORE` `SINTERSTORE`, and an empty command
- [ ] a subcommand form without its subcommand (`CONFIG`, `CLIENT`) is refused
- [ ] every allowed command and every listed refusal is in a table-driven test; a mutation that drops any one entry from the allow list fails a test


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
