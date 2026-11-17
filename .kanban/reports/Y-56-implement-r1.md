# Y-56 — implement r1

## What changed

| file | change |
|---|---|
| `src/db/count.rs` | `spawn` takes `cancel: Arc<AtomicBool>` (as the query cancel does). `count` runs connect and read through a new `cancellable` helper that re-polls the future and looks at the flag every `CANCEL_POLL` (50 ms); when the flag is set the future — and with it the tiberius client and its socket — is dropped, the thread answers `Err("the count was cancelled")`, notifies and ends. |
| `src/ui/app/paused.rs` | `CountRows` takes the flag: `Fn(ConnConfig, String, Arc<AtomicBool>, egui::Context)`; `start_count` hands the count the link's own `cancel_flag()`. |
| `src/ui/app.rs` | the real `count_rows` passes the flag to `db::count::spawn`. |
| `src/ui/app/connection.rs` | `close_link` raises the link's cancel flag before the link goes, so disconnecting (and every other path that closes a link) takes a running count down with it. |
| `src/ui/app/tests/paused.rs` | new test `closing_the_link_cancels_its_count_and_drops_its_late_answer` — closing the link raises the flag the count watches, and a total that arrives afterwards is not drawn (no "150 000", no paused bar). Fake counter updated to the 4-argument seam. |
| `tests/live.rs` | new live test `closing_the_link_ends_a_running_count_and_its_session`: a count on a scratch login (`osprey_live_count`) over `WAITFOR DELAY '00:00:30'; SELECT COUNT_BIG(*) …`; its session is seen in `sys.dm_exec_sessions`, the flag is raised, the count thread must be over within `COUNT_GONE_WITHIN` (1 s, proven by the thread's own `notify`), its answer must be the cancel text, and the server must hold no session for that login any more. Existing count test updated for the new signature. |

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

→ clean; **2028 passed, 0 failed, 6 ignored** (lib) and every integration/example suite green
(3, 1, 4, 2, 7, 16, 6 passed). No release-only sort perf test failed.

Live SQL suite (the card changes a query path):

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live -- --ignored --test-threads=1
```

→ **109 passed, 0 failed** in 97.7 s (108 before + the new one).

`cargo test --test uat -- --ignored --test-threads=1` (same prefix, the app against real links, which
is what `close_link` now touches) → **15 passed, 0 failed**, 4 filtered out.

Both new tests were mutation-checked: with the flag ignored in `count` the live test fails
("the count thread was still running a second after the cancel"); with the `store` removed from
`close_link` the app test fails ("the count was left running").

## Measurement — `examples/perf_load.rs` (release, this worktree)

`PERF_ONLY=threads_real_links PERF_LINKS=20 cargo run --release --example perf_load`

| measure | this card | perf-round baseline |
|---|---|---|
| threads per link | 1.05 | 1.05 |
| threads 2 s after the app is dropped | 2 | 2 |
| RSS with 20 links / after close | 30 720 / 28 944 KiB | 31 360 / 29 584 KiB |

Default set unchanged: `idle_20_links_50_tabs` median 0.27 ms (p95 0.29), `tab_switch_50_tabs`
median 0.81 ms (p95 0.86), `startup_1k_100k` idle median 0.15 ms — all on the report's numbers.

The count path itself is measured by the live test, not by `perf_load` (which never pauses a run):
with the fix the count thread is over **40 ms** after the flag is raised and SQL Server stops
holding its session **~350 ms** later; without it the thread is still running after a second and the
server keeps the session for the whole 30 s of the `WAITFOR`.

## Open / notes

- `cancellable` in `src/db/count.rs` is a copy of the private helper of the same name in
  `src/db/worker.rs` (same 50 ms poll, same shape). Sharing it means touching `src/db/worker.rs`,
  which is outside this card's boundaries; worth a follow-up card or a later merge.
- A count is cancelled by the link's flag only. Pressing `No` (the app drops the receiver) still
  lets the count run to its answer and throw it away: `std::sync::mpsc::Sender` has no
  `is_connected`, so there is no cheap "nobody is waiting" signal. Out of the card's scope.
- The count shares the link's cancel flag with the run, so `Stop` on a paused run also cancels a
  count in flight for that run — the count is only asked for that run's total, so this is the
  wanted coupling.
- Environment: the SQL Server container `mssql-ui-test` ran out of memory mid-session (error 701,
  "insufficient system memory in resource pool 'internal'"), which made 51 live tests fail with
  "no SQL Server answered". `docker restart mssql-ui-test` restored it; the suite then passed in
  full. Not caused by this change.

## Commits

- `621bdce` Y-56: a count dies with its link
- `0f94892` Y-56: live test that a cancelled count leaves no thread and no session
- `308eca5` Y-56: import the atomic Ordering in the connection module

KANBAN-DONE Y-56
