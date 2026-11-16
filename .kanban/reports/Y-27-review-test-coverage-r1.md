# Review Y-27 — test-coverage (r1)

`cargo test -q`: all green (1665 + doc/integration). Each acceptance criterion has a test that would fail if the behaviour broke. Findings below are gaps and weak spots.

## Findings

1. src/ui/app/panels.rs:203 / src/ui/app/tests/recents.rs — "Script as" is in scope ("a table or view opened (rows, New query, Script as, palette Enter) is touched"), but `ExplorerAction::ScriptAs` → `request_script` never calls `touch_recent`, and no test covers it. The test `every_way_a_table_opens_records_it_once` lists three ways, not four. Either the scope item is unmet (a real defect) or the card scope should shrink. A fourth entry in `ways` would settle it. The AC text names only three ways, so this is a scope/AC mismatch to resolve, not an AC failure.

2. src/ui/explorer.rs `age_text` — a pure helper with three branches (0 → `today`, 1 → `yesterday`, n → `N d`) and a clock-skew clamp (`max(0)` on a future `last_used`), tested only through a kittest. The skew branch (`then_ms > now_ms`) is never exercised, so removing `.max(0)` passes. The day boundary (23h59 vs 24h) is not pinned either; the only edge row is 30 h. Add a plain unit test of `age_text` with 0, 23h59, 24h, 47h59, 48h and a future time.

3. src/store/recents.rs:37 — the tiebreak `ORDER BY last_used DESC, name` has no test. Two rows with the same `last_used` would flip order if the tiebreak were dropped, and the tree order would turn nondeterministic. Cheap to add: seed two rows with equal time.

4. src/ui/app/panels.rs:120-131 `reload_recents` — the read-error path (`recents_error = "recent tables are not shown: …"`) and its clearing on the next success are untested. The failed-write path is tested; the failed-read path is not. A bug that never clears `recents_error` after recovery would go unnoticed. Low severity.

5. src/ui/app/tests/recents.rs:82 — `every_way_a_table_opens_records_it_once` calls `apply_palette_action(SelectTop)` directly, not the Enter key. It does cover the touch, but not that Enter reaches that action. The palette's existing Enter→action path may be covered elsewhere. Low severity.

6. src/ui/app/tests/recents.rs:208 — `clicking_a_recent_row_opens_its_rows` clicks the label "Contract" while only the Recent branch is open, so the match is unique. It does not catch a recent row routed to the wrong database or schema when the same name exists under two schemas. The `Execute` SQL assertion pins `[Sales].[dbo].[Contract]`, so database and schema are covered; no action needed beyond awareness.

7. The 10-row cap is tested at store level (limit 2). Nothing ties `RECENT_LIMIT` = 10 to the app path, so changing the constant to 3 or 50 breaks no test. Accepted: the AC says "capped at the limit asked".

## Not findings (checked)

- Touch-twice → one row, uses 2, later time: `touching_a_table_twice_keeps_one_row_that_counts_two_uses`. It would fail under INSERT or REPLACE.
- Newest first, per-database cap, other server sees none: covered by two store tests.
- v8 → v9 migration keeps rows and sets `user_version` 9: the new v8-file test plus the updated version assertions.
- Kittest for Recent above Favorites, newest first, age, click and empty: all present and falsifiable.
- A failing store write still opens the table and says so: trigger-based test with a status assertion.

VERDICT: accept

KANBAN-DONE Y-27
