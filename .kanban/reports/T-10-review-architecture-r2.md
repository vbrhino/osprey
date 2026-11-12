# T-10 review — architecture, round 2

Round-1 findings:
- Stray `*.rs-E` files: fixed. 70e0bca removes them; `git ls-files | grep -c -- '-E$'` = 0; `git diff build...HEAD --stat` lists only 13 `.rs` files (`ui/tabs.rs` plus `ui/app` callers and tests).
- `index_mut()` extra accessor: note only, unchanged.

Fix introduced no new defect:
- `run.rs`: sort_table_tab now borrows via `table_mut()` instead of clone and reassign; same behaviour.
- `view.rs`: the Clear arm uses a `match` on `tab.source`; the same filters/search are cleared.
- `cargo clippy --all-targets -- -D warnings` clean; `cargo test -q` passes (1265 passed, 0 failed).

VERDICT: accept

KANBAN-DONE T-10
