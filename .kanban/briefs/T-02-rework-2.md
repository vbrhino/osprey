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


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# T-02 review — test-coverage (r1)

Ran `cargo test -q`: 1227 passed, 0 failed. Findings:

1. src/ui/complete.rs:~503 (`ascii_class`) — no test hits the new ASCII fast path's edge cases: needle longer than name (`checked_sub` → None), empty needle, uppercase needle vs lowercase name (needle lowercased only in `Needle::new`), non-ASCII name with ASCII needle (must fall back to `matches_at`). An off-by-one in `1..=last`, or dropping `to_ascii_lowercase` on the needle, would pass the suite. Existing tests cover only "ord" (lowercase) and the new `x_ab` tail match. Add a table-driven test over `complete` (or `match_class` directly) with: `AB` vs `ab_2`, needle longer than name, name `Ünder_ab`/`café` with needle `ab`/`caf`.
2. src/ui/complete.rs:~535 (`fold` non-ASCII branch) and `Needle.ascii = None` path — no catalog name or typed word with non-ASCII chars is completed anywhere in the tests (`café` only sits in a string literal). The slow path kept for non-ASCII is untested after the refactor; a bug splitting the two paths (e.g. ASCII needle folded as non-ASCII) would go unnoticed. Add a test with `É`-named object and `é`/`É` filter.
3. src/ui/complete.rs:1145 — early-stop test covers only the `Trigger::Objects`-less `FROM` case with schema `dbo`. Not covered: (a) `schema.name` label prefix counted as class 0 toward `limit` (e.g. filter `sal` → `sales.lines`); (b) `Some(schema)` branch with the `eq_ignore_ascii_case` skip before the stop; (c) the `None` branch where `matches` already holds class-0 column matches when `objects_in` starts (initial `prefixes` count) — a bug there drops or reorders candidates and passes. Add cases for (a)–(c).
4. examples/perf_core.rs:200 — acceptance criterion is p95 ≤ 1.5 ms, but `is_over` gates on the **median**; `budget_ms: 1.5` is therefore not enforced against p95. A p95 regression to e.g. 5 ms with median 0.5 ms would pass the gate. The only automated check of the 20k criterion also lives in an example, not `cargo test`; the in-tree perf test (`a_thousand_objects…`, line ~1163) is `#[ignore]` and 1 000 objects. Gate `complete_20k` on p95 (or add an ignored 20k test asserting p95).
5. examples/perf_core.rs:~296 — the sanity check only asserts `got` is non-empty; it does not check that the tails hit the intended trigger (keyword / table / column). If `o.col` stopped resolving the alias it would still return keywords/objects and time a different path. Assert candidate kind or count (`limit` reached) per tail.




