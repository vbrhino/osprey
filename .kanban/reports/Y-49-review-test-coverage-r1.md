# Y-49 review — test-coverage (r1)

Checked: `git diff build...HEAD` (tests/uat/sql.rs, tests/uat/support.rs); `cargo test --test uat -q` → 4 passed, 14 ignored (UAT scenarios need the live MSSQL/Redis/ES env and were not run here).

Findings:
- tests/uat/support.rs `click_row` — the label-over-value precedence (database picker shows the open database as a value) and the settle-before-click loop have no test of their own. Only the UAT scenarios cover them, and they need the live env. Minor; the pure helper `row_name` is tested.
- tests/uat/support.rs unit test — `row_name` cases cover no glyph, glyph, star+glyph, longer name, word in longer name, no name. Not covered: a name behind plain spaces only, or a non-private-use character before the name. Minor.

AC1 (scenarios green): covered by the changed scenarios themselves (`open_orders` and `browsing_a_table_shows_its_first_thousand_rows` now use `click_row`), which fail with the "no tree row" assertion if the tree shape or glyph handling breaks again.
AC2 (screenshots): `uat.shot(...)` calls are unchanged in all steps.

No actionable defects in this facet.

VERDICT: accept
KANBAN-DONE Y-49
