# F-04 review — test-coverage (r1)

Ran `cargo test -q`: green. The live test was not run: it needs `REDIS_TEST_PASSWORD`, which I don't have. Port 16379 is up.

Findings:

- src/kv/reply.rs:`write_utc` (test `slowlog_entries_read_as_rows`) — only 2023-11-14 and the epoch are covered. A leap day (2024-02-29), 2000-03-01 / 1900-03-01 (century rules), a Dec 31 / Jan 1 year boundary and a negative `seconds` all go untested. A wrong constant in this hand-rolled civil-date algorithm would pass today. Add a table test.
- src/kv/reply.rs:`slowlog_set` — only the full 6-field entry is tested. Untested: an empty slow log (header columns only, 0 rows); a pre-4.0 entry with 4 parts, where the client cell must be NULL; a non-array command or time, which must give NULL cells. The `_ => &[]` and `is_some_and` fallbacks have no test. A panic or a wrong NULL here shows on a real server.
- src/kv/reply.rs:`commandstats_set` — the test has no line missing a field (the NULL path of `field()`), no empty `INFO commandstats` (a header only), and a `VerbatimString` reply only. The RESP2 `BulkString` path of that dispatch arm is covered only by the ignored live test. A regression in the `BulkString | VerbatimString` guard for `INFO commandstats` would go unseen by `cargo test`. Add a unit case with `bulk(..)` and a lowercase `info CommandStats`, if `arg_is` is meant to be case-insensitive.
- src/kv/reply.rs:`clients_set` — a value containing `=` (for example `name=a=b`, which `split_once` must keep whole) and an empty `CLIENT LIST` reply are untested. Low severity.
- src/kv/worker.rs:438 — the `#`-line skip in `execute` has no unit test. Only the ignored live test covers it, and that test checks only the outline. If the skip is removed, `cargo test` stays green and every bundled Redis diagnostic fails at runtime with a parse error. Test it through the worker's `execute` or a seam if one exists, else accept the live test.
- src/engine/mod.rs:`hash_lines_are_not_redis_commands` — fine on its own. The gate and the worker each decide separately that `#` is a comment, and no test ties the two together. `every_bundled_script_passes_the_read_only_gate` checks only the gate. A mismatch between the gate and the worker (for example a `#` after leading whitespace) would pass.
- src/diag/mod.rs:`the_bundled_scripts_are_listed_for_their_own_engine_only` — `load(Kind::Redis, None).len() == 4` asserts a count only. It would not notice a swapped or duplicated entry, such as slowlog listed twice and config missing. Assert the titles. No test checks that `commandstats.redis` carries `delta_key == "command"` after parsing; the compare feature depends on it.
- tests/live_redis.rs:~578 (`the_bundled_diagnostics_run_on_a_read_only_profile`) — assertions are shallow:
  - The slow-log entries set (`slow[1]`) is never checked: no check that the `PING` row is there, that it carries the right command, or that `duration_us` is a number.
  - The clients assertion `matches(" | ").count() >= 1` would pass for almost any row, and `starts_with("set 0 id:,addr:")` pins the field order of the server version.
  - `ping,` in commandstats is a substring match.
  - The test restores `slowlog-log-slower-than` to a hard-coded 10000 only on success. A failed assert leaves the shared server at threshold 0. It also overwrites whatever the server had before. Read the old value first and restore it in a guard.
- AC "runs on a read-only profile without override" — covered only by that ignored live test, using `read_only = true` and an override of false. The offline check `every_bundled_script_passes_the_read_only_gate` covers it for the gate, so the AC is covered, but only by that one test.

No test is useless: all the new unit tests catch a plausible bug. The gaps above are mostly edge cases and the unit-level coverage of the worker.

VERDICT: accept

KANBAN-DONE F-04
