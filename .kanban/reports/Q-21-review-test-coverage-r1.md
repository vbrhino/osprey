# Q-21 review — test-coverage — round 1

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (797 unit). Live suite on 16379 with `REDIS_TEST_PASSWORD='Local_Test_9!'`: 7/7 green.

## Findings

1. **src/kv/worker.rs:298-308 — SELECT followed by a failing line: no test, and the code gets it wrong.** `report_context` only runs after `QueryDone`; `SET a 1\nSELECT 3\nGET` ends in `QueryFailed`, the session sits in db 3, the UI still shows 0 and files the next query under the wrong DbKey. AC "`SELECT n` updates the context" covers this. Add a live test (SELECT then server error → `ContextChanged(database "3")` still arrives) and fix.

2. **src/kv/worker.rs:199-212 / tests — connect without the required password reports `Connected { server: "Redis" }`, not `ConnectFailed`; no test.** Seen live: with `REDIS_TEST_PASSWORD` unset, connect succeeded, `INFO` got `NOAUTH`, `server_version` swallowed it, and every later command failed with `NOAUTH`. AC: "failure → `ConnectFailed`". Add a live test with an empty/wrong password → `ConnectFailed`. The fix: let an `INFO` error reply (NOAUTH/WRONGPASS) fail the connect.

3. **tests/live_redis.rs — parse error → `QueryFailed`, rest skipped: untested.** No test sends an unterminated quote. Removing the `break` at worker.rs:250, or sending the line anyway, passes everything. Add: `SET k 1\nGET "oops\nSET k 2` → `QueryFailed`, one set for line 1, `k` still `1`.

4. **tests/live_redis.rs:264 — refusal "rest is skipped" untested.** The read-only tests use one-line scripts. A refusal that `continue`d instead of `break`ing passes. Add a multi-line script: `GET k\nSET k x\nGET k` on a read-only connection → one set, then `QueryFailed`. Same gap for a server error (test at :301 is one line too).

5. **tests/live_redis.rs:105 (`sets`) — `ResultStarted` and `QueryDone.total_rows` never asserted.** `sets` drops `ResultStarted`; no test reads `total_rows`. `total_rows = …` instead of `+=`, a missing `ResultStarted`, a wrong `set_index` or columns that don't match the rows all pass. AC: "`ResultStarted`/`Rows` per line and one `QueryDone` with the total rows". In the GET/HGETALL test, assert the event order (`ResultStarted{0}`, `Rows{0}`, `ResultStarted{1}`, `Rows{1}`, `QueryDone{total_rows: 3}`) and the columns.

6. **worker.rs:246 — blank lines inside a script untested.** Only `String::new()` without a connection (unit test :524). Add a blank or whitespace-only line mid-script to a live test: no set for it, no `set_index` gap, and no server error from an empty command.

7. **worker.rs:241 — cancel between lines: untested.** `execute_clears_the_cancel_flag_before_it_starts` runs without a connection, so it only catches a removed `store(false)`, never the check in the loop. Add a live test: a script of many `PING` lines, set `cancel` after the first `Rows`, expect `QueryFailed("cancelled")` with fewer sets than lines. Scan cancel (:323) is untested too.

8. **tests/live_redis.rs:351 — the scan test would pass with `MATCH` dropped or the prefix left unescaped.** The scratch db holds only the test's own keys, so an unfiltered `SCAN` returns the same three. Seed a sibling key outside the prefix (e.g. `…scan-of-a-prefix-x`) and, for escaping, scan a prefix holding `*` next to a key it must not match. `glob_escape` (:509) is a private-helper test that shows the string, not that `scan` uses it.

9. **worker.rs:339-340 — `complete: false` at the 10 000 limit untested.** `break true` on both arms passes. One `MSET` line with 10 001 keys under a prefix, then scan → `complete == false`, `keys.len() >= 10_000`; clean up with `UNLINK`/`DEL`.

10. **tests/live_redis.rs:25-37 — the live suite passes green with nothing tested.** `live_server()` returns `None` when `REDIS_TEST_PORT` is unset, and every test `return`s ok, so `--ignored` without env reports 7 passed. `tests/live.rs:41` panics when its env is missing; do the same here. A missing password should fail loudly, not as six unclear assertion failures (see 2).

11. **tests/live_redis.rs:198 — version and non-zero db on connect only weakly pinned.** `starts_with("Redis ")` passes for any parsed line. Add a unit test of `redis_version` on a sample `INFO server` reply (CRLF, `redis_version:7.2.4`, a `redis_git_sha1:` decoy). The connect test uses db 0 only, so a `ContextChanged` hard-coded to `"0"` passes. Connect with `db: 2`.

Not testable cheaply, no finding: the 30 s read timeout (worker.rs:197), `dedup` after a rehash (:347).

VERDICT: rework

KANBAN-DONE Q-21
