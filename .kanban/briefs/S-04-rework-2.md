# S-04 — Elasticsearch index tabs: search box, chips, sort

You implement card S-04 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/S-04-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Point-and-click Elasticsearch search, as in the section `Point-and-click search, server health, install` of `.kanban/architecture.md`. The table tab path is the model end to end:
`grep -rn "FilterColumn\|FilterValue\|cycle_order\|show_filter_bar" src/ui`.

## Constraints
- `src/ui/app.rs` is the struct, constructors, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/*.rs` by concern, tests in `src/ui/app/tests/*.rs`. Keep `app.rs` from growing.
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200.
- UAT: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' cargo test --test uat -- --ignored --test-threads=1` (all scenarios stay green).

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/` (the default); never set `CARGO_TARGET_DIR` to a shared dir.

## Boundaries
`src/ui/app/**`, `src/ui/app.rs` (minimal), `tests/uat/es.rs`.

## Acceptance criteria
- [ ] opening an index asks `ListFields` for it when the tree has no fields yet; chips use the mapping type (`operators`)
- [ ] search box + Enter, or Apply: the editor gets `query.console(types)` and it runs; a translator error shows in the status line and sends nothing (tested)
- [ ] header click on an index tab cycles the server order and re-runs; on a text field without keyword the status says so (tested)
- [ ] header menu `Filter on column` adds a chip with the type's default operator and focuses it; cell menu Filter on this value / Exclude add Equals / NotEquals and run (tested with a fake ES handle)
- [ ] a UAT scenario `finding_paid_orders_of_one_customer_without_a_query`: open `shop-orders-2026`, add chip `customer_id = 42` and `status` = `paid`, Apply → the status shows the hit count and every visible `status` cell reads `paid`; then type `Gent` in the search box of `shop-customers` → only customers in Gent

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
# S-04 review — test-coverage, round 1

Checked: `git diff build...HEAD`. `cargo fmt --check`, `clippy -D warnings` and `cargo test -q` pass (1004 unit tests; the UAT is `#[ignore]`).

## Findings

- `src/ui/app/tests/index_tabs.rs` (no test) — **AC4: `Filter on this value` (Equals) has no test.** Only `Exclude this value` is tested (`exclude_this_value_runs_the_cell_as_must_not`). The AC names both. If `exclude` were hard-coded to `true`, or Equals were wired to the wrong menu item, nothing would fail. Add a test: click "Filter on this value" on a cell, then assert an Equals chip and one Execute with the clause in `filter`/`must`.
- `src/ui/app/tests/index_tabs.rs:262` — **the value-filter test cannot catch a mapping-type bug.** `add_index_value_filter` prefers the mapping type over the grid's guess (`search.rs:204`). The test clicks `status`, where the grid's guess and the mapping are both `keyword`. A version that passed `type_name` straight through would still pass. Use a numeric cell instead: `customer_id` is `double` in the grid and `integer` in the mapping. Assert that the chip type is `integer` and the request carries `42`, not `"42"` or `42.0`.
- `src/ui/app/search.rs:81-85` — **AC1 "asks `ListFields` … when the tree has no fields yet": the "tree already has fields" branch has no test.** Every test opens the index without expanding it in the tree. Two plausible bugs would pass all tests: dropping the `in_tree` check (an extra ListFields on each first open), and `index_types` ignoring the tree's listing. Add a test that expands the index in the tree, answers its fields, then opens the tab. Assert that no ListFields is sent and the request is typed by the tree's mapping.
- `src/ui/app/search.rs:46-71` — **`IndexFields::apply` is untested apart from the happy answer.** Its documented behaviour has three parts, and none has a test:
  - a failed listing (`EsListFailed`) is asked again on the next open;
  - an answer under another request id (for example the tree's own listing) is not filed;
  - `forget` on reconnect drops the cached mapping.

  A swapped condition (`==` vs `!=` at :61) or a missing `forget` call would leave a stale or never-retried mapping. The chips would then silently get grid types (`"42"` as a string), which is exactly the bug AC1 exists to prevent. Add at least one test for the failed-then-retried case and one for the reconnect case.
- `src/ui/app/tests/index_tabs.rs:216` — **AC3 "cycles the server order": the third click (order off) is not tested.** The test covers ascending, then descending. A `cycle_order` that toggled between asc and desc forever, or a `sort_index_tab` that could not clear the order, would pass. Add a third click and assert `order == None` and a request without `sort`.
- `src/ui/app/view.rs:510-533` — **Remove and Clear on an index tab have no tests.** Both are new branches. Clear also wipes `query.search`, which is new behaviour, and Remove reaches the index filters through `or_else`. A Clear that left the search text, or a Remove that touched nothing on an index tab, would re-run the old request with no failing test. Add one test: chip plus search text, click Clear, assert an empty search and one Execute of the bare request.
- `tests/uat/es.rs:113` — **`wait_for("285 rows in")` hard-codes the dataset size.** The AC asks for "only customers in Gent". The loop over other cities already checks that. The literal 285 ties the scenario to one seed, and a re-seed fails it for a reason that has nothing to do with the feature. Assert that the row count changed (`!sees("1000 rows in")`, as the orders half does) instead.



