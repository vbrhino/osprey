# Y-56 — implement r2

Rework of the test-coverage findings (round 1). Architecture and code-guidelines accepted; their
taste note is folded in.

## What changed

| file | change | finding |
|---|---|---|
| `src/ui/app/connection.rs` | `close_link` also drops the pause of the profile (`self.paused.remove(&profile_id)`). A paused run is keyed by a query id of *this* connection and `Session::start_query` numbers a fresh link from 1 again, so the rows and the counted total of a closed connection must not follow it. | 1 |
| `src/ui/app/tests/paused.rs` | test renamed `closing_the_link_cancels_its_count_and_lets_go_of_the_run_it_counted`. It now asserts three things that each fail when the behaviour breaks: the flag the count watches is raised; `answer.send(Ok(150_000))` **fails** — a closed link holds no place for the count's answer, so it can never be shown; `app.paused` is empty. The vacuous "not drawn" assertions are gone. | 1 |
| `src/db/count.rs` | `#[cfg(test)] mod tests` with two server-free tests mirroring `db::worker`'s pair: `a_set_cancel_flag_ends_a_wait_on_work_that_never_finishes` (`pending()` + set flag → `None`) and `an_unset_cancel_flag_lets_the_answer_through` (`ready(5)` + unset flag → `Some(5)`). | 2 |
| `src/db/count.rs` | code-guidelines taste note: `u64::try_from` folded into the `read` block, dropping the `Ok::<i64, String>` turbofish and the `and_then`. | cg |
| `tests/live.rs` | new `a_count_cancelled_while_it_connects_ends_within_a_second`: a `half_open_proxy` that accepts and never answers, so the count is cancelled while `connect` is still open; the thread must be over within `COUNT_GONE_WITHIN` (1 s, not the 10 s connect budget) and the answer must be the cancel text. | 3 |

Not changed:

- **4** (`notify` proxies "the thread is gone"): the reviewer calls it acceptable; the 0-session
  check through `dm_exec_sessions` covers the connection, and a `JoinHandle` would prove the same.
- **5** (count shares the link's query-cancel flag): the coupling is what the card asks for
  ("as the query cancel does"); both reviews read it as intended. The reset race the architecture
  review names needs a command queued behind `close_link`, which drops the link in the same call.
  Left as is; a dedicated per-count flag is a design change, not a test.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

→ clean; **2030 passed, 0 failed, 6 ignored** (lib; +2 for the new `db::count` tests) and every
integration/example suite green (3, 1, 4, 2, 7, 16, 6 passed). No release-only sort perf test
failed.

Live SQL suite:

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live -- --ignored --test-threads=1
```

→ **110 passed, 0 failed** in 97.9 s (109 in r1 + the new connect test).

`cargo test --test uat -- --ignored --test-threads=1` (same prefix — the app against real links,
which is what `close_link` touches) → **15 passed, 0 failed**, 4 filtered out.

`PERF_ONLY=threads_real_links PERF_LINKS=20 cargo run --release --example perf_load` → 1.05 threads
per link, 2 threads 2 s after the app is dropped, 31 520 / 29 760 KiB open/closed: unchanged.

## Mutation checks (each new test, one mutation at a time)

| mutation | test | result |
|---|---|---|
| `close_link` keeps the pause | `closing_the_link_cancels_its_count_and_lets_go_of_the_run_it_counted` | FAILED — "a closed link still holds a place for the count's answer" |
| `cancellable` answers `None` for every outcome | `an_unset_cancel_flag_lets_the_answer_through` | FAILED — `left: None, right: Some(5)` |
| `cancellable` drops the flag arm | `a_set_cancel_flag_ends_a_wait_on_work_that_never_finishes` | never finishes (killed at 45 s) — same as the worker's twin |
| connect not wrapped in `cancellable` | `a_count_cancelled_while_it_connects_ends_within_a_second` | FAILED — "the count was still opening its connection a second after the cancel" |

## Open / notes

- `cancellable` in `src/db/count.rs` is still a copy of the private helper in `src/db/worker.rs`
  (same 50 ms poll). Sharing it means touching `src/db/worker.rs`, outside this card's boundaries;
  worth a follow-up.
- A count is cancelled by the link's flag only. Pressing `No` (the app drops the receiver) still
  lets the count run to its answer and throw it away: `std::sync::mpsc::Sender` has no
  `is_connected`, so there is no cheap "nobody waits any more" signal. Out of scope.
- A unit test that drives `cancellable` with a `tokio::time::sleep` work future does **not**
  exercise the 50 ms poll branch here (`timeout(50 ms, sleep(100 ms))` came back `Ok` after
  ~200 ms in this environment), which is why the pair uses `pending()` / `ready()` like the worker
  tests do. The slow-read path is covered by the live test instead.

## Commits

- `9d72572` Y-56: a closed link lets go of its pause, and the count's wait gets its own tests
- `44f453b` Y-56: tests for the count's own wait and a closed link letting go of its pause

KANBAN-DONE Y-56
