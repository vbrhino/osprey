# F-21 — Script as CREATE / SELECT / INSERT / UPDATE / EXEC

You implement card F-21 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-21-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Generates text only; running it meets the gate.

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
`src/db/catalog.rs`, new `src/sql/script_as.rs`, `src/ui/explorer.rs`, `src/ui/app/**`, `tests/live.rs`.

## Acceptance criteria
- [ ] table DDL recreates PK, defaults and FKs on an empty database (live test)
- [ ] identity and computed columns left out of INSERT
- [ ] EXEC lists every parameter with its type as a comment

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
# F-21 review — test-coverage, round 1

`cargo test -q` passes. The live test is `#[ignore]` and was not run (no server).

Criteria: all three have a test. Findings are about gaps and weak assertions.

## Findings

1. src/sql/script_as.rs:~380 (`create_carries_...`) — the AC "table DDL recreates PK, defaults and FKs" is checked with `contains` on fragments. Two bugs would pass:
   - Wrong clause order or a missing `;` between statements.
   - A composite PK or FK emitting the wrong column order.
   No unit test has a multi-column PK or FK, although `name_list` and the fold in `script_foreign_keys` exist for that case. Add one exact-output CREATE test with a 2-column PK and a 2-column FK.

2. src/sql/script_as.rs (`column_line`) — `PERSISTED` computed columns (`computed.1 == true`) are untested in the unit tests. The unit fixture only uses `false`. The live test covers it only indirectly, through the subject comparison, and a dropped `PERSISTED` would still diff as a persisted flag. Assert `[total] AS (...) PERSISTED` in the unit test.

3. src/sql/script_as.rs (`action`) — the ON UPDATE branch is untested. The fixture's `on_update` is `NO_ACTION` and the live test has no ON UPDATE. If `ON DELETE` and `ON UPDATE` were swapped in `create`, the fixture would not notice. Add an FK with `on_update: "SET_DEFAULT"` and check that the underscore becomes a space.

4. src/sql/script_as.rs (`insert`) — the `DEFAULT VALUES` branch (all columns server-filled) is untested. Without it, an empty column list would emit invalid `INSERT INTO t ()`. Likewise, `update` returning `Err("no column to update")` is untested. Add one test for each.

5. src/sql/script_as.rs (`script`) — the dispatch error arms are untested:
   - `Exec` on a table.
   - Non-`Exec` on a routine.
   - `Update` and `Delete` on a view (only `Insert` is tested).
   - `Delete` output is never asserted anywhere, although the DELETE template is in scope.
   Add exact-string tests for `Delete` and `Select` on a table, and error tests for the arms above.

6. src/sql/script_as.rs (`exec`) — the no-parameter case (`EXEC [db].[s].[p];`) is untested. A procedure with no parameters could regress to a trailing-newline or malformed `EXEC` line.

7. src/sql/script_as.rs — `timestamp` omission is tested only for INSERT and UPDATE, and the `rv` column is in the fixture. `server_filled` also matches case-insensitively, but only the lowercase name is exercised. This is acceptable. The SELECT test does not include `rv`, so nothing checks that SELECT keeps server-filled columns.

8. src/db/catalog.rs (`script_*_query`, `type_expression`, row folding in `script_primary_key` and `script_foreign_keys`) — no unit test. Existing neighbours (`fold_foreign_keys`) have unit tests. The folding logic here is pure and testable if split out of the async functions. Today only the ignored live test exercises it, and the live test has no composite FK, no `char`/`varbinary`/`nchar` or `max` types, and no `numeric`/`time`/`datetimeoffset`. A wrong branch in `type_expression` (for example `nvarchar` length not halved, or the `-1` case) would ship unnoticed. The live comparison also cannot catch it for types it does not use.
   - Extend the live fixture with an `nchar(10)`, a `varchar(max)`, a `varbinary(16)` and a `time(3)` column, plus one composite FK. The subject-equality assertion then covers them.

9. tests/live.rs:~3010 — the INSERT assertion in the live test checks only the column list. It does not check that the identity column and the computed `total` are absent from the VALUES. The live test also never runs the generated INSERT, so the claim that the template is valid T-SQL is unproven. Run `INSERT ... DEFAULT VALUES` or a filled template once, or at least assert the placeholders.

10. tests/live.rs — the live subject comparison would pass if `script_subject` returned the same wrong data for both databases (for example, dropping defaults). The comparison is subject-to-subject and only proves create→read round-trips. The source is never compared against hand-written expectations. Add one direct assert on the source subject: `identity == Some(("5","2"))` for `script_customer`, the default constraint name, the PK kind `NONCLUSTERED` and `on_delete == "SET_NULL"`. Without them, a regression that loses data on both sides stays green. The `script_customer` seed of 5 and increment of 2 are exactly what the test sets up for this.

11. src/ui/app/tests/catalog.rs:1141 — only the success path of `show_script` is tested. Untested:
   - The stale `request_id` being dropped.
   - Error text reaching `definition_error` (for example `INSERT` on a view, `EXEC` on a table).
   - The `Event::ScriptSubjectFailed` handling in `drain_events`.
   - `definition_error` clearing on the next success.
   Add a stale-id test and a failure test. Both are plausible regressions in the `definition_id` sharing with the definition flow.

12. src/ui/explorer.rs — which kinds get which menu entries is untested. For example, procedures offering only EXEC and tables/views offering the five scripts. This is a pure choice (`TABLE_SCRIPTS` and the `kind == Procedure` branch) buried in `show*` drawing code, so it is exempt unless extracted. Views offer INSERT/UPDATE/CREATE/DELETE that always fail with "needs a table", and nothing pins that behaviour. Either test or filter the menu by `is_table`.

13. src/sql/script_as.rs (`a_view_only_has_a_select`) — asserts only `is_err()`, so any error passes. Assert the message (`"INSERT needs a table"`), otherwise a wrong branch such as `"no column to update"` would satisfy it.

## Test-quality notes

- `exec_lists_every_parameter...` and `insert_and_update_leave_out...` are exact-string and valuable.
- The `!text.contains("[shop]")` assertion in the CREATE test is good.




