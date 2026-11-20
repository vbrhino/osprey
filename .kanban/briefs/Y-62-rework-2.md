# Y-62 — Ask before a table-tab sort or filter that scans a big table

You implement card Y-62 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-62-*.md`. Nothing else on the
board concerns you.

## Goal
Design: `~/Agent/ce/mssql-ui/design-slow-query-guard.md` §1, §3, §4, §5 (slice 1 minus the header glyph). Architecture section "Slow query guard".

## Pointers
- `src/ui/app/run.rs:515` `run_table_query`, `:530` sort, `:549` filter on value; `src/sql/table_query.rs` (`Filter::predicate`, `FilterOp`); `src/ui/run_gate.rs` (`ConfirmKind`, dialog); `src/db/catalog.rs:65` (`DbObject.rows`), `:817` `row_count_query`, `:747` index query (mirror); reading connection: architecture "Threads and data flow".
- Live seed for the test: create `guard` database in the test fixture setup the live suite already uses (see `tests/live.rs`).

## Constraints
- Fail open: any error reading index facts means no dialog.
- `decide` stays pure; the slow check is a separate pure function called next to it.

## Boundaries
`src/sql/slow.rs` (new), `src/sql/mod.rs`, `src/ui/run_gate.rs`, `src/ui/app/run.rs`, `src/ui/tabs.rs` (facts on the tab), `src/db/*` (facts request), `src/store/settings.rs`, `src/ui/settings.rs`, `tests/live.rs`, tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# Y-62 review — test-coverage, round 1

Read-only review of `git diff build...HEAD`; reviewed by reading, test suite not re-run.

All five acceptance criteria have a test that would fail if the behaviour broke. The `slow_reason` unit tests and the five kittests cover Cancel, Run anyway, the checkbox, small/indexed tables, and one facts read per tab. The remaining gaps are untested edge cases and one weak test.

## Findings

1. `src/store/settings.rs:507,515` — `slow_rows` / `set_slow_rows` have no store test. `row_limit` has a roundtrip test (store/settings.rs:1152-1161). A wrong setting key, or a broken default when unset, reaches users and no test fails. Needed: unset → 1 000 000, set 0 survives reopen as 0 (not the default), set 250 survives reopen.

2. `src/ui/app/ai.rs:241` and `src/ui/app.rs:542` — nothing tests that `SettingsAction::SlowRows` is stored, or that the stored value is loaded into `settings.slow_rows` at startup. Every kittest runs on the default threshold. If the setting were never loaded or never applied, the "Preferences" scope item would be dead and all tests would stay green. Needed: one app-level test with `settings.slow_rows = 0` (no dialog on a big unindexed sort) and one with a custom threshold. Together they prove `run.rs:567` reads the setting rather than a constant.

3. `src/ui/app/run.rs:549-570` — the filter path through `run_table_query` has no kittest, only the sort path. The card says "sort or filter". A guard wired only to the order would pass every current UI test. Needed: a kittest with a filter chip on an unindexed column of a 2M-row table → asks. A second, with a seekable filter on an indexed column → no dialog.

4. `src/ui/app/run.rs:561` — the `Loading` state has no test. A click while facts are still pending must run unasked. It is the first-second behaviour of every freshly opened tab. Also untested: a facts answer for a tab closed meanwhile is dropped (`file_slow_facts` / `awaiting_slow_facts`), and a stale `request_id` is ignored.

5. `src/ui/app/view.rs:813` / `run_gate.rs:173` — no test that ticking the checkbox and then pressing Cancel does not remember the table. This is the classic bug: `dont_ask` is read before the answer is known. The code is correct today because `keep_slow_ok` sits inside `Some(true)`, but it is the plausible regression. Needed: tick, Cancel, click again → asks again. No test either that Override and Write dialogs show no checkbox and keep the `Confirm` label.

6. `src/db/catalog.rs` test `the_index_leads_are_the_first_key_column_of_a_usable_rowstore_index` — substring assertions on the SQL text restate the implementation and catch no real bug. A reworded query would break it, and a wrong query would not. The behaviour (disabled, filtered, included-only, nonclustered-leading, columnstore) is covered only by the live test. The live test seeds a PK on `id` only. Needed: seed a nonclustered index leading `a`, a disabled index on `b`, a filtered index on `c`, and a table with a clustered columnstore. Assert the exact leads and `columnstore`. Drop the substring test or keep it as a smoke test only.

7. Kittests have no test for the `Unknown` facts state after a failed read other than sort. This is acceptable as is, so no finding. The index-lead test for `columnstore` never goes through the UI either, and the unit test covers it.

8. Minor: `src/sql/slow.rs` `an_empty_filter_asks_nothing` covers an empty value. There is no case for `IsNull` on an indexed column (seekable → none) or `IsNull` on an unindexed column (asks). `in_query` treats `IsNull`/`IsNotNull` specially, and only `IsNotNull` is exercised.




