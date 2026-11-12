# F-26 — Run one script on several connections

You implement card F-26 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-26-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Per-connection gates stay in force.

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. Seed data:
`examples/seed_fixtures.rs` (demo_shop, shop:*, shop-*).
- Live and UAT runs: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`src/ui/app/**`, `src/ui/tabs.rs`.

## Acceptance criteria
- [ ] each connection's own gate and confirm rules apply; a refused write on one does not stop the others (tested with fakes)
- [ ] one failure shows only in its tab; cancel stops all

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# F-26 review — test-coverage (r1)

Ran `cargo test -q run_on`: 3 new tests pass (the other 3 matches are older tests).

Findings:

1. src/ui/app/tests/run_on.rs:~160 (cancel test) — the tab of the connection whose question was open at Cancel (prd) is never asserted, and `cancel_run_on` (run_on.rs) only marks `run.waiting` tabs as `STOPPED`. The asked tab was already popped from `waiting`, so it is left with its old status. The test asserts only acc (still waiting). Either a real defect (the prd tab looks idle/blank after cancel) or an untested behaviour; no test fails if the asked tab is left unmarked. Add an assertion on prd's status.

2. src/ui/app/tests/run_on.rs (cancel test) — never asserts that a tab with cancel sent is not marked failed or that a connection already done (not running) is left untouched; also no test that `request_cancel` on a tab outside the run returns false and falls through to the normal single-tab cancel (`cancel_run_on` → `false`). A bug cancelling every run, or hijacking ordinary cancels while a run is open, is uncaught.

3. src/ui/app/run_on.rs `retire_run_on` / the `self.run_on.is_some()` guard in `run_on` — untested. If retirement breaks, `run_on` stays `Some` and every later "Run on…" silently does nothing (`return` at the top of `run_on`). Missing test: run to completion via `drain_events`, then `run_on` again opens new tabs. Also no test that a run is not retired while a question is open or tabs wait.

4. src/ui/app/run_on.rs `continue_run_on` — the `cannot_start` branches (`NOT_READY`, `ANOTHER_RUNNING`) are untested, and so is "queue goes on after that tab fails" (acceptance: a refused/failed one does not stop the others). The first test only covers a DB-thread refusal, not a start-time refusal. Add a test: one connection still opening (no server) or already running + others run.

5. src/ui/app/tests/run_on.rs first test — quiet-first ordering (asking tabs queued after quiet ones) is only checked indirectly. The input order `[52, 51, 54, 53]` helps, but nothing fails if the partition is dropped and a question on prd blocks tst. Weak: `sent_execute(&tst_sent)` after `run_on` would fail without the partition, so this is actually covered; no action unless tab-order is intended (low).

6. src/ui/app/view.rs (`Some(false) => declined_in_run_on`, `show_tab` failure → `continue_run_on`) — the `TAB_GONE` path is untested: closing the asked tab while others wait must not stall the queue. A missing `continue_run_on` there would hang acc forever with no test failing.

7. src/ui/app/run_on.rs `run_on` — no test for empty `profiles`, profiles without an open link (skipped), or `run_on` while a run is active (guard). `open_run_on` (pure list-building: only connections with a profile id, none ticked) is untested, though it is not drawing code.

8. src/ui/app/tests/run_on.rs second test (`a_failure_shows_only…`) — only the DB-thread failure path with two quiet connections; does not cover a `NOT_CONFIRMED`/`NOT_READY` failure leaving the others' status unchanged. Acceptable, but weaker than the criterion "one failure shows only in its tab" when the failure is a client-side one (see 4).

Not findings: picker window and button drawing (`show_*`, exempt).




