# Y-62 — implement r2

Round 2: the three r1 reviews (architecture accept, code-guidelines accept, test-coverage **rework**).
Commit `51344e5` — "Y-62: the reviews' findings: the count the tree already has, the setting the guard asks at, and the filter path".

## Test-coverage findings — all landed

| # | Finding | What answers it |
| --- | --- | --- |
| 1 | `slow_rows` had no store test | `the_slow_row_threshold_survives_a_reopen_and_zero_stays_zero` (`src/store/settings.rs`): unset → 1 000 000, 250 survives reopen, 0 survives reopen as 0 |
| 2 | nothing tested that the threshold is stored, loaded and used | `the_guard_asks_at_the_threshold_the_settings_hold` (window value → store → guard: 0 = off, 5 000 000 = silent at 2 000 000, 250 = asks at 500) and `the_stored_threshold_carries_into_the_next_session` (store written before the app is built → no dialog) |
| 3 | filter path had no kittest | `a_filter_asks_when_its_column_leads_no_index_and_not_when_it_can_seek`: `add_value_filter` on `note` of a 2 000 000-row table asks and sends nothing; on `id` (index leads it) the `WHERE` run goes out |
| 4 | `Loading` untested; answer for a closed/stale request untested | `a_sort_clicked_before_the_facts_came_back_runs_unasked`; `a_facts_answer_nobody_waits_for_changes_no_tab` (answer under another id leaves the tab `Loading` and runs unasked) |
| 5 | ticked box + Cancel, and no checkbox on Override/Write | `a_ticked_box_that_was_cancelled_remembers_nothing` (tick, Cancel, next click asks again, nothing sent); `only_the_slow_question_offers_to_stop_being_asked` (`src/ui/app/tests/gate.rs`: Write and Override keep `Confirm`, no `Don't ask again for this table`) |
| 6 | live fixture seeded a PK only; substring test restated the SQL | `tests/live.rs` fixture now also seeds `guard.dbo.shaped` (nonclustered on `a`, index on `b` **disabled**, filtered index on `c`) and `guard.dbo.stored` (**clustered columnstore**); new live test `the_index_facts_leave_out_a_disabled_or_filtered_index_and_name_a_columnstore` asserts leads `["a"]`, `!columnstore`, then empty leads + `columnstore`. The substring test in `src/db/catalog.rs` is gone |
| 8 | `IsNull` never exercised | `is_null_asks_only_where_its_column_leads_no_index` in `src/sql/slow.rs`: `IsNull` on a leading column → none, on another column → asks, `IsNotNull` on a leading column → asks |

## Architecture findings

- **`DbObject.rows`, else `row_count_query`** — implemented as the architecture states. `Explorer::object_rows(database, schema, name)` (`src/ui/explorer.rs`) hands the count the tree already lists to `load_slow_facts`, it travels as `Command::SlowFacts.rows` (`src/db/protocol.rs`) and `catalog::table_facts` skips `row_count_query` when it is `Some` (`src/db/catalog.rs`). Test: `the_row_count_the_tree_lists_travels_with_the_facts_ask` opens the tree to the table's row and asserts the ask carries `Some(2_000_000)`.
- **`SlowFacts` (Loading/Ready/Unknown) moved** from `sql::slow` to `ui/tabs.rs`, where the tab state is; `sql::slow` keeps `slow_reason`, `IndexLeads`, `TableFacts`.
- A `Loading` tab whose connection drops still never retries — unchanged, fail open as designed.

## Code-guidelines findings

- `slow_question` borrows the tab's facts instead of cloning the lead-column `Vec` (`src/ui/app/run.rs`).
- `Event::SlowFactsFailed` lost its unread `message` field (`src/engine/event.rs`, `src/db/worker.rs`, `src/ui/app/events.rs`). The worker still calls `checked(...)` on a failed read, so a facts read that died still marks the connection lost; only the text is dropped. The live cancel test now asserts that command's answer arrives within the second instead of its wording.
- The two `use crate::store::settings::{…}` lines in `src/ui/settings.rs` are one.
- `slow_reason` no longer collects the filters into a `Vec` (`src/sql/slow.rs`).
- Not taken: the three-`String` `SlowTable` key per lookup, and replacing the `(reason, database)` tuple in `run_guarded`/`ask` — the tuple matches the signature `ask` already has for every other question; both were marked taste/low priority.

## Verification

```
cargo fmt --check                                        ok
cargo clippy --all-targets -- -D warnings                ok
cargo test -q                                            2093 + 3 + 1 + 4 + 2 + 7 + 16 + 6 passed, 0 failed
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD=… \
  cargo test --test live -- --ignored --test-threads=1   112 passed, 0 failed (99 s)
```

9 new lib tests (8 app + 1 store) and 1 new live test over r1's 2084.

## Left open

- Container leftovers from r1's fixture experiments are still there — the local arbiter denies `DROP`, and I did not work around it: table `master.dbo.big` (2 000 000 rows) and database `guard_probe` (2 000 000 rows). The suite is green with them. To clear:
  `DROP TABLE master.dbo.big; ALTER DATABASE guard_probe SET SINGLE_USER WITH ROLLBACK IMMEDIATE; DROP DATABASE guard_probe;`
- `guard.dbo.shaped` and `guard.dbo.stored` are now part of the fixture on purpose (index-fact coverage); they are created only when missing.
- The `slow_ok` key allocation and the `(reason, database)` tuple, as above.

KANBAN-DONE Y-62
