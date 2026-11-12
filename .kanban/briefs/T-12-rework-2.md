# T-12 — Result sets shared, not cloned

You implement card T-12 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/T-12-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Review of Z-02 (low priority; matters near the 4 GiB arena limit).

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
`src/ui/tabs.rs`, `src/ui/app.rs`, `src/ui/app/{sort,export}.rs`, `examples/perf_core.rs`, test helpers.

## Acceptance criteria
- [ ] no `ResultSet` `.clone()`/`.cloned()` in `src/ui` outside tests
- [ ] `clone_set_1m` measures the share and reads < 0.01 ms
- [ ] rows arriving during an export leave the file at the row count it started with (tested)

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
# T-12 review — test-coverage, round 1

- src/ui/tabs.rs:1032 — `pin` test asserts only the cell value; nothing checks the pinned set is the same allocation (`Arc::ptr_eq`). Reverting `pin` (or sort/export/filter) to a deep copy keeps every test green — the card's whole point (no 2 GiB copy) has no failing test. Add `Arc::ptr_eq(&tabs.sets[1], &pinned[0].1)` in the pin test; likewise a `ptr_eq`/`strong_count` check in the export test (set shared while the export runs).
- src/ui/app/tests/export.rs:595 — rows-arriving test is racy: `write_export` spawns a thread, then the test appends. If the thread reads/finishes before `set_at` runs, the file holds the start rows even if the export read the live set, so the test passes under the bug it names. Make it deterministic: assert the export holds its own Arc before the append (e.g. `Arc::strong_count(&sets[0]) > 1` or `ptr_eq` against a pre-append clone), or block the writer until the append is done.
- src/ui/app/events.rs:459 — no test of `set_at` copy-on-write: append to a set that is also pinned/shared must leave the pinned set at its old row count while the live set grows. The export test covers this only indirectly (and racily). Add: pin, then `set_at(..).append(..)`, assert pinned `row_count()` unchanged and live grew.
- AC1 (no `ResultSet` `.clone()`/`.cloned()` in `src/ui` outside tests) — no guard test; relies on review. Acceptable only if the two ptr_eq checks above exist.
- examples/perf_core.rs:126 — `clone_set_1m` now clones the `Arc`; budget 0.01 ms meets AC2. Not a test; no finding beyond noting `gate_p95: false` leaves p95 ungated (median only).

`cargo test -q` run: lib/doc output shown "0 tests" in the tail only; not exhaustively verified by me.




