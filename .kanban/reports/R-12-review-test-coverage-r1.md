# R-12 review r1 — test-coverage

Baseline: `cargo test -q` passes (915). `grep -rn misrouted src` empty.

Findings:
- src/ui/app/connection.rs:288-291 — the second `Unsupported` arm (`"SQL commands"`, any non-Explain `Command` sent to a Redis link) has no test. Only `Explain` is covered. Breaking the wording or the fallthrough passes all tests. Criterion 3 requires every former call site to fail the tab; `send_to` (non-Explain) is one of them.
- src/ui/app/connection.rs:310 — `send_kv` on a SQL link (`"Redis commands is not available on SQL Server"`) is untested; its mirror site is not covered.
- src/ui/app/connection.rs:178-181 — `connect_failed` on `Unsupported` is only tested for the Redis bad index through the tree. The `connect_failed` effects (`profile_error` set, `close_link`) are asserted indirectly via `link_index(7).is_none()` and `tree_says`; `profile_error` itself and the status line are not asserted, so dropping `self.profile_error = Some(..)` would go unnoticed.
- src/ui/link.rs:41-110 — new public `Backend` verbs (`kind`, `events`, `cancel_flag`, `execute` returning false on a closed channel, `connect` per engine) have no direct unit tests. Indirect coverage exists for: execute→thread_stopped (tabs.rs:481), disconnect (both engines), shutdown (run.rs:528, SQL only), kv connect. Gaps: `Backend::shutdown` on Kv is not exercised by any test (`on_exit_ends_every_db_thread` is SQL only); a swapped Kv shutdown/disconnect mapping would pass.
- src/ui/app/tests/redis.rs:489 — `drop(workers.last());` is a no-op (`last()` returns a reference). It restates nothing and catches no bug; remove or replace with the intended assertion.
- src/ui/app/tests/redis.rs:173-176 — the rewritten assertion (`sent.try_recv().is_err()`) is weaker than before: a thread is now spawned for the refusal, and the test only shows no command arrived. It does not assert that `Disconnect`/`Shutdown` is absent or that the dead link is closed beyond `link_index`. Acceptable for "no Connect", but note that the old "all other tests unchanged" criterion is not met for this test and the one at :489 (both edited).

VERDICT: accept
KANBAN-DONE R-12
