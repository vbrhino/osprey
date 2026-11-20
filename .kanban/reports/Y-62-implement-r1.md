# Y-62 — implement r1

Branch `Y-62`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-62`.
Commits: `8e230c8` (guard, facts, dialog, setting) and `1e4cf68` (app tests + live fixture).

## What landed

| Piece | Where |
| --- | --- |
| `IndexLeads`, `TableFacts`, `SlowFacts`, pure `slow_reason` | `src/sql/slow.rs` (new), registered in `src/sql/mod.rs` |
| one facts reading per opened table tab | `Command::SlowFacts` (`db/protocol.rs`) → `catalog::table_facts` = `index_leads_query` + `row_count_query` (`db/catalog.rs`), on the reading connection in `db/worker.rs` → `Event::SlowFacts` / `SlowFactsFailed` (`engine/event.rs`) → `Tab::slow` (`ui/tabs.rs`), started by `load_slow_facts` from `open_table_tab` and the follow-open |
| the ask | `run_table_query` → `slow_question` → `run_guarded` → `ConfirmKind::Slow` in `ui/run_gate.rs`: title "This may run long", button "Run anyway", checkbox "Don't ask again for this table" → `App::slow_ok` (session, keyed connection + database + schema + table) |
| threshold | `slow_rows` in `store/settings.rs` (`DEFAULT_SLOW_ROWS` = 1 000 000, 0 = off), row "Ask before a slow sort or filter" in Preferences |
| fail open | `SlowFactsFailed`, unknown row count, threshold 0, columnstore → no dialog |

`decide` untouched; `slow_reason` is a separate pure function called next to the gate.

## Acceptance criteria

| Criterion | Covered by |
| --- | --- |
| unit `slow_reason`: unindexed sort → reason, leading column → none, `Like` on indexed column → reason, one seekable AND-ed filter → none, columnstore → none, under threshold / unknown rows / threshold 0 → none | `src/sql/slow.rs::tests` (7 tests) |
| kittest: header click on a 2 000 000-row table with no index on the column shows the dialog; Cancel sends nothing; Run anyway sends the sort; with the checkbox the next sort on that table runs unasked | `src/ui/app/tests/slow.rs`: `a_sort_over_a_big_table_no_index_leads_asks_and_cancel_sends_nothing`, `run_anyway_sends_the_sort_the_dialog_named`, `the_checkbox_stops_asking_about_that_table_and_only_that_table` |
| kittest: small table or indexed column runs at once | `a_small_table_or_an_indexed_column_sorts_without_asking` |
| live (14330): seeded `guard.dbo.big` (2 000 000 rows, PK on `id`), index facts list `id` only, sorting on `note` asks, on `id` does not | `tests/live.rs`: `create_guard_database` + `the_slow_guard_reads_the_rows_and_index_leads_of_a_two_million_row_table` |
| index facts are one query per opened tab (counter), none per click | `the_facts_are_read_once_per_tab_and_never_per_click` |

Extra coverage that came out of the wiring: `a_table_whose_facts_cannot_be_read_sorts_without_asking` (fail open), `the_question_names_its_table_and_its_database` (the dialog names the table's own database), and `Command::SlowFacts` added to `every_command_that_waits_on_the_server_can_be_cancelled`.

## Verification

```
cargo fmt --check                                        ok
cargo clippy --all-targets -- -D warnings                ok
cargo test -q                                            2084 + 3 + 1 + 4 + 2 + 7 + 16 + 6 passed, 0 failed
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD=… \
  cargo test --test live -- --ignored --test-threads=1   111 passed, 0 failed (104 s)
```

No release-only sort perf test was touched. Redis/ES live suites not run: the card touches neither.

## Notes for the overseer

- **Live fixture seeds by doubling, then trims.** A recursive-CTE seed of 2 000 000 rows did not finish inside the suite's 30 s per-query window on the 14330 container (it ran minutes at 100 % CPU). The fixture now doubles rows out of themselves (2 097 152) and cuts back to exactly `GUARD_ROWS`; both statements are no-ops once the table holds the count, so a second run of the suite does not pay for the rows again. Verified end to end against a fresh database, not only against the already-seeded one.
- **The fixture moves the connection into `guard`** with `use_database` before creating `dbo.big`; without it the table is built in `master` and the guard reads an empty table.
- **Leftovers in the `mssql-ui-test` container** from fixture development, deliberately not dropped — the local arbiter denies `DROP` statements, and I did not work around it: table `master.dbo.big` (2 000 000 rows) and database `guard_probe` (2 000 000 rows). The full live suite is green with them present. To clear:
  `DROP TABLE master.dbo.big; ALTER DATABASE guard_probe SET SINGLE_USER WITH ROLLBACK IMMEDIATE; DROP DATABASE guard_probe;`
- `mssql-ui-test` was restarted once to clear the runaway seed query; the container's other data is unchanged.
- **A sort clicked while the tab's facts are still in flight runs unasked** — the same fail-open rule as a reading that failed. The reading starts when the tab opens, so this only covers the first moments of a tab.
- Don't-ask is per connection + table, session only (persisting it is out of scope).

KANBAN-DONE Y-62
