# F-19 — Table details panel

You implement card F-19 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-19-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Fixed catalog SELECTs like `db::catalog`.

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
`src/db/catalog.rs`, `src/ui/` (new panel), `src/ui/app/**`, `tests/live.rs`.

## Acceptance criteria
- [ ] a composite FK shows all column pairs; included columns apart from keys
- [ ] size falls back to row count without `VIEW DATABASE STATE`
- [ ] loads once per open; live test on demo_shop.sales.orders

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

### architecture
# F-19 review — architecture, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.
Scope clean: no `Cargo.toml`, `lib.rs` or other-module changes; the DB thread owns the client; `std::sync::mpsc`; UI sends a command and drains events.

## Findings

- src/ui/app/details.rs:11 (called per frame from src/ui/app/view.rs:~507) — `load_details` skips only `Loading`/`Ready`, so a `Failed` tab re-sends `TableDetails` on every frame the Details view is on screen. The doc comment says "an answer that failed is asked for again" but nothing gates it: failure → next frame → new request → failure → ... A permanent failure (table dropped: `not found: ...`, no permission, dead reader) becomes an unbounded request loop against the server, with the error flickering between spinner and message. Breaks the criterion "loads once per open". Fix: also skip `Failed` (retry only on a fresh open of the view or an explicit user action). The test covers only the Loading/Ready path; add a `Failed` case asserting no second request.

## Not findings (checked)
- Event routing in `session.rs` and `failure_of` in `worker.rs` are complete for the new command/events.
- `awaiting_details` matching on `Loading(request_id)` correctly drops stale and closed-tab answers.
- Size fallback uses `sys.partitions`, not `dm_*`, and is unit-tested.





### code-guidelines
# F-19 review — code-guidelines, round 1

fmt, clippy `-D warnings` and `cargo test -q` are clean.

## Findings

- src/ui/app/details.rs:11-16 + src/ui/app/view.rs:503-507 — `load_details` only returns early for `Loading` and `Ready`, and `Failed` is deliberately asked for again. It runs every frame while the Details tab is shown. A failed answer (`Failed`) is re-requested on the next frame: `Loading` -> `TableDetailsFailed` -> `Failed` -> re-ask, without end. Each cycle sends a command to the DB thread and runs the full catalog query set, and each event wakes a repaint. A permanent error (not found, no permission) becomes a tight request loop. Fix: retry only on an explicit user action (or on tab re-entry), not per frame; no test covers the `Failed` path.
- src/db/catalog.rs:`table_details` — `size` is computed with `?` on the permission check and the size query. Size is the only part that must degrade; an error in `HAS_PERMS_BY_NAME`/`dm_db_partition_stats` fails the whole view instead of falling back to the row count. Minor, same defect class as the fallback criterion.
- src/ui/details_view.rs:`Details` lives in the view module, but `Tab` (tabs.rs) and the app layer depend on it — a state type in a draw module. Taste only; no action required.

## Not findings
- No `#[allow]`, no dead code, borrowing is idiomatic (`&[ForeignKey]`, `&str`).





### test-coverage
# F-19 review — test-coverage (r1)

`cargo test -q` passes. The `#[ignore]` live tests were not run (no server).

## Findings

1. src/ui/app/details.rs:13 (no test) — A `Details::Failed` tab is asked for again on every frame, because only `Loading` and `Ready` stop `load_details`. No test covers a failed answer. The one app test only sends `TableDetails`, never `TableDetailsFailed`. A failed load (permission, dropped table) would send a request per frame, which breaks "loads once per open". Assert that `Failed` is filed under the tab and then pin the intended behaviour: no re-request, or exactly one on a deliberate retry.
2. src/ui/app/view.rs:144,503 (no test) — The Details slot appears only on table tabs, and a non-table tab on `ResultsTab::Details` falls back to `Set(0)`. Nothing tests either. A query tab that shows a Details tab, or a stuck `Details` slot after the tab changes, goes unnoticed.
3. src/ui/app/tests/details.rs:18 — "Loads once per open" is only half tested. The test never switches to another results tab and back after the answer arrives, so it would not catch a reload on tab switch. It does not check that a second table tab files its answer separately. It does not check that `awaiting_details` drops the answer of a closed tab.
4. src/ui/details_view.rs:84,94,100 — The pure helpers `index_label`, `count_text` and `megabytes_text` have no tests. Plausible bugs: PK and unique shown the wrong way round, and `None` rendered as `0` instead of a dash. The dash is how the size fallback shows in the UI, so "falls back to row count" has no UI-side test.
5. src/db/catalog.rs:1130 — `the_row_count_fallback_reads_no_database_state` only checks that the SQL text contains or lacks "dm_db". It would pass on a broken query. It also does not cover the fallback branch in `table_size`: permission flag 0 gives rows only, and flag 1 gives rows plus sizes. Only the ignored live test covers that branch. Pull the branch out as a pure function of (flag, rows) and test it, or accept that this criterion depends on the live test alone.
6. src/db/catalog.rs `fold_indexes` — Only a single index with 2 keys and 1 include is tested. These cases are not:
   - two indexes, which check the boundary on `last.name != row.name`
   - a row with `column: None`
   - `primary_key`, `unique` and `filter` carried over
   - the key order
   
   A fold that merges indexes or drops the filter would pass.
7. tests/live.rs:2712-2750 — The live test never asserts three things the story lists: the unique/PK flags, the filter, and triggers. The column default is also unasserted. Triggers have no test at all, in either the unit or the live tests, and the filter is untested too. Both are named in the scope. A wrong `tr.parent_id` join, or an ignored `filter_definition`, would go unnoticed.
8. tests/live.rs:2792 — The fallback assertion needs `DETAILS_LOGIN` to lack `VIEW DATABASE STATE`. The test never checks that precondition. A login that inherits the permission would make the fallback test pass without exercising the fallback. Add an assertion such as `HAS_PERMS_BY_NAME(..)=0` for that login.
9. src/ui/app/tests/details.rs:41 — The `asked[0] + 1` stale-id probe is good. There is no test for `Command::TableDetails` failing when the worker is not connected, which would exercise the `not connected` path in `handle`.

Criteria coverage:
- Composite FK: unit fold test plus live test. Covered, but the live test is ignored.
- Included columns apart from keys: unit test plus live test. Covered.
- Size fallback without `VIEW DATABASE STATE`: live test only (see 5 and 8).
- Loads once per open: partly covered (see 1 and 3).
- Live test on demo_shop.sales.orders: present.

## Judgement

Finding 1 is a real hole against the "loads once per open" criterion, and it points at a probable request-per-frame defect on failure. Findings 2 to 8 are gaps of lower weight.




