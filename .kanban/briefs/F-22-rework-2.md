# F-22 — FK navigation from a cell

You implement card F-22 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-22-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Uses `sys.foreign_keys`/`sys.foreign_key_columns`, cached per table.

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
`src/db/catalog.rs`, `src/ui/app/**`, `tests/live.rs`.

## Acceptance criteria
- [ ] a composite FK filters on all columns; a NULL FK shows no action (tested)
- [ ] the new tab shows its chips; works across schemas (live test)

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
# F-22 review: test-coverage (r1)

Findings:

1. src/ui/app/tests/follow.rs (whole file) — the PK side, `Referencing rows` from `details.referenced_by`, has no app-level test. Every test uses `references` only. — A bug there (pairs swapped, wrong label, wrong target schema/table, `referenced_by` not iterated) goes unnoticed. This is half the card scope. Add: a tab whose details hold `referenced_by`, right-click a PK cell, click `Referencing rows: <tbl>`, assert the child tab, its chips on the child column, and the SQL.

2. tests/live.rs:~2960 — the live test only asserts `parent.referenced_by[0].table`, not its `pairs`. It does not check which column is "here" and which is "there" for the reverse direction. — A swapped pair order in the catalog query for `referenced_by` passes. Assert `pairs` of both directions, and ideally run the reverse query (child rows for parent 1,2).

3. tests/live.rs:~2945 — the acceptance criterion "the new tab shows its chips; works across schemas (live test)" is covered only through hand-built `TableQuery`/`Filter` and a hardcoded type "int". The live test does not go through `follows_of`/`follow_link`, so it does not test chips or the type name taken from the real result set. — The live test restates the unit logic; it catches little beyond the catalog schema name. Acceptable only if finding 2 is fixed or `follows_of` is fed the live details.

4. src/ui/app/follow.rs:46-70 (`add`) — untested branches:
   - a set missing one column of the key gives no entry (partial composite key);
   - column match is case-insensitive;
   - duplicate label gets `(key name)` appended;
   - `follows_of` returns nothing when details are not Ready, the tab is not a table tab, or the slot is not `Set`.
   — each is a plausible regression (a partial-key entry would filter on a column that is not there). Add a pure unit test on `follows_of`; the branches are cheap to assert.

5. src/ui/app/tests/follow.rs:35-52 — test 1 asserts `filters.len() == 2` but not the chips' columns/values. The SQL check covers the query, not that the tab's `filters` (the chips) match it. — chips could drift from the query unnoticed. Assert `table.filters` columns/values.

6. src/ui/grid.rs:1006 — the grid test never right-clicks a column outside `cols`, so `entry.cols.contains(&col)` is untested. — an entry showing in every column's menu passes. Add a one-column-outside case.



