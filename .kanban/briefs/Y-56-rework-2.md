# Y-56 — A row count dies with its link

You implement card Y-56 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-56-*.md`. Nothing else on the
board concerns you.

## Goal
Finding 8 of `~/Agent/ce/mssql-ui/perf-round.md`: `src/db/count.rs:14-26`, `src/ui/app.rs:610`.

- Measure with `examples/perf_load.rs` (merged by Y-58; until then copy the scenario you need from the
  Y-48 worktree `~/Work/.worktrees/mssql-ui/Y-48/examples/perf_load.rs`). Release: `cargo run --release --example ...`.

## Boundaries
`src/db/count.rs`, `src/ui/app.rs`, `src/ui/app/*`, `tests/live.rs`, tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# Y-56 review — test-coverage, round 1

Scope: `git diff build...HEAD`. I read the diff and the surrounding code. I did not run the suite.

## Findings

1. `src/ui/app/tests/paused.rs:~194` (`closing_the_link_cancels_its_count_and_drops_its_late_answer`): the "late answer is dropped" half passes whether or not any drop logic exists.
   - `close_link` removes the link, and `show_results` and `paused_rows` need a link, so the bar is gone either way.
   - The card's second criterion (a count answer arriving after the link closed is dropped, not shown) is therefore only vacuously covered.
   - `close_link` leaves `self.paused[profile_id]` in place, and the test never inspects it.
   - After the late `Ok(150_000)`, the stale entry may become `Count::Known(150_000)` on the next `poll_count`. If the same profile reconnects and pauses, the bar could show that old total.
   - Fix: assert on `app.paused` (no `Known` total for the profile after the drain), or reconnect the profile and assert the bar does not show 150 000. Alternatively, make `close_link` clear `paused` and assert that.
   - The first half (the flag is raised) is a real assertion.

2. `src/db/count.rs` (`cancellable` and `count`): there is no unit test for `cancellable`.
   - The sibling `db/worker.rs` has `a_set_cancel_flag_ends_a_wait_on_work_that_never_finishes` and `a_wait_ends_on_the_flag_and_otherwise_returns_the_answer`. This copy has none.
   - Bugs these would catch:
     - an inverted flag check (cancel when unset), which breaks every count;
     - a flag that is ignored, so a hung server never ends;
     - a restarted future instead of a re-polled one.
   - The live test covers only a set flag during a slow read, and it needs a server (`#[ignore]`). The default `cargo test` run has no coverage of this path.
   - Fix: add two unit tests with `pending()` and `ready()` futures, modelled on the worker tests. They need no server.

3. `src/db/count.rs`: the cancel path during connect (`Some(...)` / `None` on the `connect` call, returning `CANCELLED`) has no test.
   - A cancel that lands while the connection is being opened is the other branch that must drop the half-open connection.
   - The live test cancels only after `sessions_of(..., 1)`, so the session already exists and the connect phase is never cancelled.
   - Fix: a unit test of `count`/`cancellable` with a pending connect future and a set flag. Or a live test that sets the flag immediately after `spawn` and expects 0 sessions and the `CANCELLED` answer.

4. `tests/live.rs:~1710` (`closing_the_link_ends_a_running_count_and_its_session`): the "no extra thread" criterion is proxied by `notify`.
   - `notify` fires before the closure returns, so "the thread is gone" is inferred, not observed. The 0-session check does cover the connection.
   - Acceptable. Optional hardening: keep the `JoinHandle`, or compare the process thread count.
   - Not a defect.

5. Flag sharing with query cancel is untested.
   - The count shares the link's query cancel flag.
   - `stop_paused` and `run_on` set it, so Stop on a paused run also cancels the count. This is probably fine.
   - `execute` clears the flag at the start of every query. A count still running when the user starts a new query on the same link would then lose its cancel signal until `close_link` sets it again.
   - Neither interaction has a test. If the coupling is intended, one test should pin it.
   - Minor.

## Check

- Live criterion (slow count, cancel, thread gone within 1 s, 0 sessions): covered, with the 1 s bound, the `CANCELLED` answer, and a session count taken before and after through `dm_exec_sessions` for a dedicated login.
- The existing live test was updated to the new signature and still asserts a count of 50 000 on its own connection.



Reason: finding 1 means the acceptance criterion "a count answer arriving after the link closed is dropped, not shown" has no test that would fail if the behaviour broke. Finding 2 is a cheap server-free gap in the same facet.


