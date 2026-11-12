# F-21 review — test-coverage, round 2

`cargo test -q` passes (1235 + others). The live test is `#[ignore]` and was not run (no server). Judged `git diff 0d86631 63da932`.

## Round 1 findings

| # | Status | Evidence |
|---|--------|----------|
| 1 | fixed | `create_keeps_composite_key_order_actions_and_persisted`: exact-string CREATE with a 2-column PK (reversed order) and a 2-column FK. Live test adds `script_pair` / `script_pair_child`. |
| 2 | fixed | Same test asserts `[sum] AS ([a]+[b]) PERSISTED`. |
| 3 | fixed | Same test: `on_update: SET_DEFAULT` gives `ON UPDATE SET DEFAULT`, and `NO_ACTION` on delete gives nothing. A swap would fail. |
| 4 | fixed | `a_table_the_server_fills_gets_default_values_and_no_update`: `DEFAULT VALUES` and `Err("no column to update")`. |
| 5 | fixed | `DELETE` and `SELECT` are exact-string. `exec_and_table_scripts_refuse_the_wrong_object` covers Exec on a table and Insert on a routine. The view test covers Create, Insert, Update and Delete with exact messages. |
| 6 | fixed | A parameterless procedure asserts `EXEC [d].[dbo].[p];`. |
| 7 | fixed | The exact SELECT includes `[rv]`. |
| 8 | fixed enough | The live fixture adds `nchar(10)`, `varchar(max)`, `varbinary(16)`, `time(3)` and a composite FK. The source types are asserted directly (indices `[4..8]` match the column order). No unit test for the catalog folding; not required. |
| 9 | fixed | The live INSERT asserts that `[id]`, `[total]`, `<id,` and `<total,` are absent. |
| 10 | fixed | Direct asserts on the source subject: identity `(5,2)`, the default constraint, the PK kind, `on_delete == SET_NULL`. |
| 11 | fixed | `a_failed_or_stale_script_answer_opens_no_tab`: a stale failure is dropped, the current failure reaches `definition_error`, and no tab opens. |
| 12 | not addressed | The menu choice (views offer scripts that always fail) is still untested. It is drawing code and exempt, and the failure path is covered by finding 5. Not a defect of this facet. |
| 13 | fixed | The view test asserts the exact `"<KIND> needs a table"` message. |

## New defects from the fixes

None. The refactor of `script()` keeps the Exec-on-view path returning "EXEC needs a procedure", which is exercised by the Exec-on-table test.

VERDICT: accept

KANBAN-DONE F-21
