# Q-21 — implement report (r2)

Branch `kanban/Q-21`, commit `dfdea11` (on top of r1 `9980a69`).

## Files

| File | Change |
| --- | --- |
| `src/kv/worker.rs` | context reported after a failed query; an `INFO` error reply ends the connect; `connect_timeout` parameter dropped; `glob_escape` unit test dropped (covered live) |
| `src/kv/protocol.rs` | `url()` builds the host without cloning it |
| `tests/live_redis.rs` | rewritten: 7 → 14 live tests, `outline` assertion helper, loud env handling |

## Findings fixed

| # | Finding | Fix |
| --- | --- | --- |
| arch-1 / cov-1 / cg-3 | `SELECT` then a failing line left the UI on the old database | `execute` now ends `reported && report_context(open, uplink)` — the context event follows `QueryFailed` as it follows `QueryDone`. Live: `a_failing_line_after_a_select_still_reports_the_database` (`SELECT 1\nNOSUCHCMD` → `failed …`, last event `context 1`) |
| arch-2 / cg-1 | `connect_timeout` threaded through `run`/`handle` for no caller | parameter dropped; `connect` uses `CONNECT_TIMEOUT` |
| cov-2 | wrong/absent password reported `Connected { server: "Redis" }` | `server_version` returns `Result`: the `INFO server` reply is the connection's first command, and a server that answers it with an error (NOAUTH/WRONGPASS/NOPERM) ends the connect with the server's words. Live: `a_wrong_password_ends_the_connect` |
| cov-3 | parse error → rest skipped: untested | `a_parse_error_ends_the_query_and_skips_the_rest_of_the_script`: `SET k one\nGET "oops\nSET k two` → one set, `failed`, three events, `k` still `one` |
| cov-4 | refusal / server error: rest skipped untested | `a_read_only_refusal_skips_the_rest_of_the_script` (`GET k\nSET k x\nGET k` on a read-only connection) and `a_server_error_skips_the_rest_of_the_script` (`SET k one\nGET\nSET k two`) — both assert one set, then `failed`, then nothing |
| cov-5 | `ResultStarted` and `QueryDone.total_rows` never asserted | new `outline` helper renders every event as one line (`set <i> <cols>`, `rows <i> <cells>`, `done <total>`, `failed <msg>`, `context <db>`); the GET/HGETALL test compares the whole sequence: `["set 0 value:", "rows 0 ada", "set 1 field:,value:", "rows 1 name,ada \| city,gent", "done 3"]` |
| cov-6 | blank lines untested | that same script carries an empty line and a spaces-only line: no set for them, no gap in the numbering |
| cov-7 | cancel between lines, and scan cancel, untested | `a_cancelled_script_stops_at_the_line_it_reached` (1 000 `PING` lines, flag set after the first `Rows` → `failed cancelled`, fewer sets than lines) and `a_cancelled_scan_reports_scan_failed` (5 000 keys, flag raised from a thread until the answer arrives → `ScanFailed "cancelled"`) |
| cov-8 | scan test passed with `MATCH` dropped or the prefix unescaped | the scan test seeds a sibling one character off the prefix (`…scan-of-a-prefix-x:outside`) and asserts it is absent; new `a_prefix_holding_a_glob_character_is_matched_literally` scans folder `mssql-ui-test:glob-escape:a*:` next to a key in `…:ab:` and expects only the folder's own key |
| cov-9 | `complete: false` at the 10 000 limit untested | `a_scan_that_reaches_the_limit_reports_an_incomplete_folder`: 12 000 keys under one prefix → `!complete` and `keys.len() >= 10_000`, cleaned with `UNLINK` |
| cov-10 | suite green with nothing tested | skipping is now only for an unset `REDIS_TEST_PORT` (the brief's rule) and says so on stderr; a port that is set but not a port, the default 6379, or a missing `REDIS_TEST_PASSWORD` panics. With cov-2 fixed, a missing password also fails the connect loudly |
| cov-11 | version and db on connect only weakly pinned | connect test opens `db: 2` and compares `Connected.server` with `Redis <version>` read from the server's own `INFO server` reply (multi-line, CRLF, other `redis_` lines around it), and `ContextChanged` with `database: "2"` |

Deliberate deviation on cov-11's second half: no unit test of the private `redis_version`, and the r1 private-helper test of `glob_escape` was removed — the card forbids tests of private helpers, and the reviewer's own objection was that such a test shows the string rather than the behaviour. Both are now pinned through the live tests above.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy exit 0, no warnings; `cargo test -q` → `796 passed; 0 failed; 5 ignored` (lib), `2 passed` (example), 43 + 14 live tests ignored.

```
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' cargo test --test live_redis -- --ignored
```

→ `14 passed; 0 failed`, run four times in a row (the two cancel tests included).

## Environment hazard for the next verify run

`.cargo/config.toml` pins `target-dir = /Users/rhino/.cache/mssql-ui-target`, shared by ~90 git worktrees. Cargo's fingerprint for this package collided with another worktree's build: its `mssql_ui-*.d` listed no `src/kv/protocol.rs`/`src/kv/worker.rs`, so `cargo test` here linked a stale `libmssql_ui` and `tests/live_redis.rs` failed with "could not find `protocol` in `kv`" even though the files were present. `cargo clean -p mssql-ui` before the run fixes it; a per-worktree target dir would prevent it.

## Left open

- The 30 s read timeout is still untested: it needs a server that accepts the connection and then stalls.
- `dedup` after a rehash is untested (the r1 reviewer agreed it is not cheaply testable).
- UI wiring stays out of scope: `Backend::Kv(KvHandle)` and the key tree (Q-22, Q-24) are untouched; the app still ignores the two new events.

KANBAN-DONE Q-21
