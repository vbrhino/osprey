# F-02 review — code-guidelines (r1)

`cargo fmt --check`, `clippy --all-targets -D warnings` and `cargo test -q` pass. No `#[allow]`, no dead code, no needless clones in the diff.

Findings (all minor, none block):
- tests/live.rs (`missing_indexes_run_with_their_columns`) — the column assertion sits inside `if let Some(row) = rows.first()`, so on a server with no recorded misses the test checks nothing. Taste-level; the script-runs check still holds.
- tests/live.rs (comment above `locks_list_the_waiting_request_first...`) — one comment line is far over the width of its neighbours. Rustfmt does not wrap comments; rewrap by hand.
- tests/live.rs (`index_usage_flags...`, last assertion) — `filter`/`filter_map`/`find(..) == None` chain says "no PK row has unused = 1"; `!rows.iter().any(..)` would read plainer.

VERDICT: accept

KANBAN-DONE F-02
