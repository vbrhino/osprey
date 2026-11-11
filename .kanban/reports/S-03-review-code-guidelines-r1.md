# S-03 review — code-guidelines (r1)

fmt, clippy -D warnings, tests: clean.

- src/ui/tabs.rs:`open_index` — `query.console(..).unwrap_or_default()` swallows an error into an empty editor; a fresh query cannot fail, so `.expect("a plain search builds")` (as the test does) states the invariant. Minor.
- src/ui/tabs.rs:`sync_table` — builds the full console text every frame for each index tab just to compare; same cost shape as the table tab's `sql()`, acceptable. Name `sync_table` now also covers index; taste only.

No defects: no needless clones, no `#[allow]`, no dead code; `fields()` uses `match`, borrows.

VERDICT: accept
KANBAN-DONE S-03
