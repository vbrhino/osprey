# N-13 review — test-coverage, round 1

Scope: `git diff build...HEAD` (d0cd106, `src/store/history.rs` only). `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (174 passed).

AC → test (each fails on the named bug):

| AC | Test | Bug caught |
|---|---|---|
| trimmed SQL, re-run bumps `run_count`/`last_run`, keeps `first_run`/`favorite` | `record_query_counts_…` (:161), `record_query_trims_…` (:184) | plain INSERT, upsert overwriting `first_run` or `favorite`, no trim |
| other database/server is separate | `history_covers_only_its_own_…` (:217) | UNIQUE/WHERE missing either column (run_count 3 or extra rows) |
| blank not recorded | `record_query_skips_blank_sql` (:201) | missing guard, guard before trim |
| own `DbKey`, favorites first, newest, `limit` | :217, :251 | no `favorite DESC`, `ASC`, no tiebreak, no LIMIT |
| case-insensitive substring | :295 | `=`, GLOB, BINARY collation, missing leading/trailing `%` |
| `%`, `_`, `\` literal | :330 | each escape missing, ESCAPE clause missing |
| favorite/delete touch only that entry | :359, :396 | UPDATE/DELETE without WHERE, ignored bool, missing id erroring |

Findings (none blocking):

- `src/store/history.rs:356-391` — comment says the test catches a favorite "keyed on the SQL … restars the entry of another database", but the test uses one database with distinct SQL, so that bug passes. Add a second `DbKey` with the same SQL (as `delete_history_removes_only_its_entry` does) and assert it stays unstarred, or drop that clause from the comment. Matters because the comment overstates what is covered.
- `src/store/history.rs:295-325` — case-insensitivity is only tested on ASCII. SQLite `LIKE` folds ASCII only, so `filter("café")` misses `SELECT N'CAFÉ'`. A non-ASCII case would fail today. Either narrow the AC/doc to ASCII or fold both sides (e.g. a Rust-side `to_lowercase` filter / custom function). Low impact: SQL keywords and identifiers are mostly ASCII.
- `src/store/history.rs:336` — fixture `"SELECT aXb"` only tells results apart for a filter `a_b`, which is never queried; with filter `"_"` it adds nothing. Query `filtered("a_b")` → `["SELECT a_b"]` or drop the row.

VERDICT: accept
KANBAN-DONE N-13
