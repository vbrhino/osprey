# F-01 review — test-coverage, round 2

Scope: the round-1 findings, fixed in 47a1cb0. `cargo fmt --check`, `clippy -D warnings` and `cargo test -q` all pass; the live tests were not run.

## Round-1 findings

| # | Finding | Status |
|---|---|---|
| 1 | Bundled mssql scripts listed for Redis/ES | Fixed. `BUNDLED` is now keyed by engine. `the_bundled_sql_scripts_are_listed_for_sql_server_only` asserts that Redis and Elastic get no bundled scripts, and it would fail on the old code. |
| 2 | Activity column list unasserted | Fixed. The live test asserts all 15 column names, in order. |
| 3 | No app-level test that the palette reloads per Ctrl+P | Fixed. `a_script_dropped_while_the_app_runs_is_listed_at_the_next_ctrl_p` opens the palette, drops a file, reopens and runs it. The test would fail if the titles were read only once. |
| 4 | App tests read the real data dir | Fixed. `App::diagnostics_dir` defaults to None in `with_worker`, and only `App::new` sets `user_dir()`. The tests use a scratch dir. |
| 5 | Codes 297 and 229 untested | Fixed. A table-driven test runs over 297, 300 and 229. |
| 6 | Title fallback untested | Fixed. `a_script_without_a_title_is_listed_under_its_file_name` covers it. |

## New defects from the fix

None in this facet. The new duplicate-title rule in `load` is covered by `a_user_script_titled_like_a_listed_one_is_left_out`. The palette's `mem::take` of the diagnostic rows is put back before `draw` returns, and `draw` has no early return.

VERDICT: accept
KANBAN-DONE F-01
