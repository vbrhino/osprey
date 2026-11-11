# S-07 review — test-coverage (r1)

Ran `cargo test -q kv::`: 55 passed. The live test is `#[ignore]` and was not run.

Findings:

- tests/live_redis.rs:~800 — the `level != Unknown` check is vacuous for "Keys". `keys_item` always returns `Level::Ok`, so the check holds even if db parsing is broken (an empty "none" passes). Criterion 3 asks for items for keys. Why it matters: a regression in the real `dbN:keys=` parsing would not fail the live test. Fix: seed one key and assert the Keys value starts with `db`, not "none" or "n/a". Optionally also assert Memory and Uptime values are not "n/a".
- src/kv/health.rs:~290 — `headline` severity ordering is untested beyond a single Warn item. No test has Bad and Warn together, e.g. rdb `err` plus `blocked_clients > 0`. Why it matters: `max_by_key` picks the last item on a tie, and nothing pins that Bad beats Warn. A bug in the filter, `>=` vs `>`, or the key would not be caught. Also untested: a Bad memory headline, and a Warn memory headline (the `used of max (x %)` text).
- src/kv/health.rs:~265 — the Memory value text for the limited case (`"{used} of {max} ({percent} %)"`) is never asserted. The tests check only the level. Why it matters: a wrong percentage formula (e.g. `used / max` without the ×100) passes while the level stays correct for the test inputs. Add one value assertion, e.g. 900/1000 gives "90 %".
- src/kv/health.rs — the Fragmentation, Evicted keys, Role and Clients items are only checked for presence. Clients is checked once, in the missing-figure test. Why it matters: swapped or misspelled INFO keys (`evicted_keys`, `role`, `mem_fragmentation_ratio`) pass every unit test. Add one assertion on the healthy fixture's values.
- src/kv/health.rs — the persistence `Unknown` path is untested: an unrecognised status such as `rdb_last_bgsave_status:in-progress`, or AOF on with `aof_last_write_status` missing ("?"). Why it matters: the `level.max(...)` combination with `Unknown` is not pinned. A Bad RDB with an Unknown AOF must stay Bad.
- src/kv/worker.rs — only the no-connection path of `KvCommand::Health` is tested. The `HealthFailed(error_text)` path for a server-side INFO error is untested. Only the live test covers the success path. Why it matters: low, since this is a thin delegation, but the error branch has no test at all.

Covered well: maxmemory 0 = no limit, the 80/95 % boundaries, rdb and aof `err` → Bad, AOF ignored when off, blocked clients → Warn, multi-db key order, missing figures → Unknown, uptime units, and Health with no connection. The live test sets `read_only = true`, which exercises the gate bypass.

VERDICT: accept

KANBAN-DONE S-07
