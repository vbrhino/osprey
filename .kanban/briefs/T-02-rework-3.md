# T-02 — Completion matches a big catalog without allocating

You implement card T-02 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/T-02-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Measured by the review: the catalog scan costs 4.5–6 ms per keystroke regardless of buffer size (`src/ui/complete.rs:390-397`, `:487`). No token cache.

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
`src/ui/complete.rs`, `examples/perf_core.rs`.

## Acceptance criteria
- [ ] `complete_20k` (20 000 objects × 12 columns, tails `SEL`, `FROM obj`, `o.col`) p95 ≤ 1.5 ms (today ~5–6 ms)
- [ ] existing completion tests pass unchanged
- [ ] no `format!` or `to_lowercase` in the per-object path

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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# T-02 review — test-coverage (r2)

`cargo test -q`: 1229 passed, 0 failed. Re-check of r1 findings:

1. ascii_class edges — fixed (`ascii_and_non_ascii_names_and_filters_match_without_case`: `AB` vs `ab_2`, filter longer than name, non-ASCII names).
2. non-ASCII / fold path — fixed (same test: `Ünder_ab`, `café`, `ÉCOLE`, filter `é`).
3. limit early stop — fixed (`the_limit_counts_label_prefixes_and_earlier_column_prefixes`: label prefix, schema-skip, earlier column prefix). Minor: the `sales.` case asks limit 3 over 2 matches, so it exercises the skip but not the break; not blocking.
4. NOT fixed — examples/perf_core.rs:200 `is_over` still compares the **median** to `budget_ms`; acceptance criterion is p95 ≤ 1.5 ms. A p95 regression with a healthy median passes the gate; the `complete_20k` criterion is unenforced. Fix: gate this scenario (or all) on `p95_ms`.
5. fixed — each tail now asserts its first candidate (`SELECT`, `s0.Obj_0`, `col_0`), so a wrong trigger fails the run.

No new defects from the fixes.




