# F-10 — Plan compare

You implement card F-10 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-10-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Plans (section `DBA tools, diagnostics, editor and grid helpers` of `.kanban/architecture.md`).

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
`src/model/plan.rs` (pure diff), `src/ui/plan_view.rs`, `src/ui/app/**`.

## Acceptance criteria
- [ ] identical plans report "no differences"; a seek versus a scan on the same table is highlighted (fixtures)
- [ ] a file compares with a live plan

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
# F-10 review — test-coverage, round 1

Acceptance criteria: both have a test (identical → "no differences"; seek vs scan highlighted; file vs live plan). Findings below are gaps around them.

1. src/model/plan.rs:~1010 (`properties_differ_when_the_server_reports_other_values`) — CE version is never parsed from a fixture: no fixture has `CardinalityEstimationModelVersion`, and the test only asserts `ce_version == None`. Reading the wrong attribute, or none, passes. The card names CE version in the property table. Add a fixture or `replacen` with the attribute, and assert `Some(150)`.
2. src/model/plan.rs:~144-165 (`properties()`) — the grant fallback chain (`GrantedMemory` > 0, else `DesiredMemory`, else `SerialDesiredMemory`) is covered only by the `SerialDesiredMemory` case (2048). The Granted>0 branch and the `DesiredMemory` branch have no test, nor does a missing `MemoryGrantInfo`. Parse-level tests would fail if the order or filter broke.
3. src/model/plan.rs:~1010 — the property-differ test mutates `total_cost` and `properties.dop` on a clone, so it never shows that memory grant or CE differences from parsed XML reach a `PropertyRow`. The "Estimated rows" row (sum of roots, rounded) has no assertion at all, neither value nor differ.
4. src/model/plan.rs:~186 (`pair_siblings` `differs`) — the diff on `object` and `warnings` has no test. The seek/scan test changes only `physical_op`. Dropping `l.object != r.object` or the warnings comparison would not fail any test. Add one pair with the same op on a different table, and one with different warnings.
5. src/ui/app/plan_compare.rs:`compare_with_tab` / `show_compare_menu` / `plans_in` — the tab-vs-tab path has no test. Neither the menu filter (other tabs with documents only) nor `plans_in` skipping unreadable documents is covered. The scope says "tabs or files", and this is half of it. Add an app test with two tabs holding plans that calls `compare_with_tab` and checks the rendered pair.
6. src/ui/app/plan_compare.rs:`compare_with_path` error branch — an unreadable or invalid file should set `plan_error` and leave `plan_compare` as it was. This is documented ("leaves the plans as they were") but untested. Breaking it would replace an open comparison with garbage or clear it silently.
7. src/ui/app/plan_compare.rs:`show_compare` — `zip` silently drops statements when the two sides hold different statement counts. No test pins the behaviour (a multi-statement file against a single-statement tab). Either assert the intended behaviour or show the unpaired statements.
8. src/ui/app/run.rs:378, src/ui/app/view.rs:102 — the compare is cleared on a new run and on a tab switch. Neither line is tested. A stale comparison would stay on screen over another tab's plan. Add a test that opens a compare, switches tab or runs, and asserts `plan_compare.is_none()`.
9. `CLOSE_COMPARE` — no test clicks it or asserts the results view returns to the plain plan. Low priority.
10. The `diff_plans` operator-count assertion in `identical_plans_have_no_differences` (== 5) mostly restates the fixture. It is harmless, but it catches nothing beyond the identical check.




