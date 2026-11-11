# S-03 review — test-coverage r1

Tests run: `cargo test -q` passes.

Findings:

- src/ui/tabs.rs:73-80 — the `Err` branch of `is_ok_and` has no test. The table case has `a_table_whose_sql_cannot_be_built_keeps_its_tab`; the index case has no twin. An index tab with an unfinished filter chip (`console` returns Err) and edited text must keep `index`. If `is_ok_and` became `is_ok_and(..) || is_err()`, or `unwrap_or_default()` compared against "", no test would fail. Minor.
- src/ui/tabs.rs:1161-1174 — the detach test only uses a fresh `IndexQuery`. Nothing checks that a refined query (search/order set) whose editor text equals `console(&empty)` stays bound. A bug comparing against `IndexQuery::new(..).console(..)` instead of the tab's own query would pass, because the fresh text is the same. Minor, cheap to add: set `search`, put in the editor the text that query produces, sync, assert `index.is_some()`.
- src/ui/index_tree.rs:835-858 — `fields()` returning None for a `Failed` listing is untested; the test covers Loading, Ready and never-asked only. A bug `Failed(_) => Some(&[])` would pass. Minor.

Not findings: the AC1 reopen/keep, AC2 detach and AC3 fields cases are each covered by a test that fails if the behaviour breaks. The es.rs assertion update is correct and meaningful.

VERDICT: accept

KANBAN-DONE S-03
