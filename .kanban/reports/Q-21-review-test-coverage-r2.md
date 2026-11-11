# Q-21 review — test-coverage — round 2

Checks: fmt, clippy `-D warnings`, `cargo test -q` green (796 unit). Live on 16379 with password: 14/14 green.

## Round-1 findings

| # | Status |
|---|---|
| 1 SELECT then failure → context | fixed (worker.rs:295-304) + `a_failing_line_after_a_select_still_reports_the_database` |
| 2 wrong password → ConnectFailed | fixed + `a_wrong_password_ends_the_connect` — but see new finding A |
| 3 parse error skips rest | fixed (live_redis.rs:353) |
| 4 refusal / server error skips rest | fixed (:384, :419) |
| 5 ResultStarted, set_index, total_rows | fixed via `outline` (:331-344) |
| 6 blank lines mid-script | fixed (:334) |
| 7 cancel between lines, scan cancel | fixed (:541, :588) |
| 8 MATCH / escaping | fixed (sibling key :645, glob prefix :682); private-helper test dropped |
| 9 `complete: false` at limit | fixed (:713) |
| 10 live suite green with nothing tested | **not fixed** |
| 11 version / non-zero db | fixed (version compared with an independent `INFO`, db 2) |

## Findings

- **tests/live_redis.rs:40-43 — round-1 #10 still open.** With no env, `cargo test --test live_redis -- --ignored` reports `14 passed … finished in 0.00s` (checked). Unset `REDIS_TEST_PORT` still skips silently. Only a missing password panics, and only when a port is set. `tests/live.rs` panics on missing env. Do the same: `expect` on `REDIS_TEST_PORT`, as on the password.

- **A (new, from fix 2) — src/kv/worker.rs:199-208 — any error reply to `INFO` now fails the connect, NOPERM included.** `INFO` is in ACL categories `@slow @dangerous`, not `@read`. An ACL user limited to `+@read` is the natural account for a read-only profile, and it gets `NOPERM` and cannot connect at all, although every read command would work. Fail only on auth errors (`NOAUTH`/`WRONGPASS`, i.e. `ErrorKind::AuthenticationFailed` or those codes). Keep `NOPERM` as "Redis" without a version. Test: a live test that makes `ACL SETUSER mssql-ui-test-reader on >pw ~* -@all +@read` and connects as it → `Connected { server: "Redis" }`, then deletes the user. The wrong-password test stays as is.

VERDICT: rework

KANBAN-DONE Q-21
