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

VERDICT: rework

KANBAN-DONE Y-62
