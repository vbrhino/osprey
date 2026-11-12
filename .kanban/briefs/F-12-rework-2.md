# F-12 — Copy selection as IN-list, INSERT, Markdown, JSON

You implement card F-12 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-12-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Grid helpers (section `DBA tools, diagnostics, editor and grid helpers` of `.kanban/architecture.md`).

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
`src/model/export.rs` or new `src/model/copy_as.rs`, `src/ui/grid.rs`, `src/ui/app/**`.

## Acceptance criteria
- [ ] NULLs become `NULL`, quotes doubled, numeric columns unquoted (tested)
- [ ] column order follows the grid; 100 000 cells copy without a UI stall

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
# F-12 review — test-coverage (r1)

Ran: clippy `-D warnings` clean, `cargo test` 1106 passed. Gaps below are missing tests, not failures.

## Findings

1. src/model/copy_as.rs:30 — `NUMERIC_TYPES` is only exercised with `int` and `float`. `decimal`, `numeric`, `bigint`, `money`, `real`, `tinyint`, `smallint` are untested, so deleting or typo-ing any entry passes. `smallmoney` is emitted by `sql_type_name` (src/db/worker.rs:1148) but is missing from the list, so it is quoted as `N'1.5'`. This breaks the "numeric columns unquoted" criterion for that type. Add a table-driven test over every numeric name `sql_type_name` can emit, plus a non-numeric case (`bit`, `datetime`, `varchar` holding "123") that must stay quoted.
2. src/model/copy_as.rs:46-47 — The Markdown and JSON arms have no test. Swapping the two formats, dropping `order`, or passing `None` for it passes all tests. Criterion "column order follows the grid" is checked only for INSERT. Add one test per arm, with an `order` and a NULL cell, asserting the exact output.
3. src/model/copy_as.rs:44 — `InList` with `Some(order)` is untested. The only order test is INSERT. The `source` mapping is shared, but a regression in the InList arm (e.g. `0..rows` without `source`) would pass. Also untested: `order` shorter than the row count (the `.min`), and an empty set (`IN ()` is invalid SQL; the behaviour is unpinned).
4. src/model/copy_as.rs:83 — The INSERT NULL / quote / numeric rules are covered only through one `Some(order)` fixture (NULL and int). Quote doubling in INSERT values and column-name quoting (`quote_ident` with `]` in a name) are not asserted. Add a case with `o'neil` and a column named `a]b`.
5. src/ui/app/export.rs:179-197 — `copy_set_as` has one test, for the InList happy path. The `COPY_MAX_ROWS` guard (sets `copy_error`, copies nothing) has no test, whereas `copy_set` has such tests (tests/export.rs:385, 404). Removing the guard would let a huge set be built on the UI thread, which is the "no UI stall" criterion. A successful call also never asserts that a stale `copy_error` is cleared. The test also uses the default `query_sql`, so the `insert_table` plumbing (`copy_set_as` with `Insert` names the table of the query) is untested at the app level.
6. src/model/copy_as.rs:196 — `a_hundred_thousand_cells_copy_fast` is a wall-clock assertion (<1s) in a debug build. It can flake on a loaded CI machine, yet it would not catch a moderate regression (e.g. 5x slower). It covers only InList, not INSERT (100 000 cells of a multi-column set), the heavier path. Prefer a structural check (output length/content for INSERT with many rows) over timing, or at least add INSERT at scale.
7. src/ui/grid.rs:257 — The context menu now opens for non-filterable sets too (the `if view.filterable` moved inside). The behaviour change (Filter entries hidden, `Copy as` shown) is not asserted anywhere. `show_*` is exempt, but whether a `Copy as` click yields `GridAction::CopyAs { kind, col }` for the clicked column is testable with egui_kittest, which is already a dev-dependency. Only the app side is tested (finding 5), so the grid→action mapping and the `view.rs:633` dispatch are unverified.




