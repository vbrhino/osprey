# Y-52 review — test-coverage (r2)

Ran: `cargo test -q` passes (2016 + others), `cargo clippy --all-targets -- -D warnings` clean, `cargo fmt --check` clean.

## r1 findings

1. Tab-side invalidation — fixed. `the_bar_lists_the_folders_of_the_tabs_it_holds` rebinds the active tab (same count) and opens an unbound tab. It would fail if `bound` were compared by length only.
2. `count` half of `profiles_are_new` — fixed. `the_bar_notices_the_connections_the_saved_list_gained` grows the list at the same revision.
3. Folder dedup and order — fixed. `one_folder_is_one_row_in_the_order_the_tree_lists_them` asserts one row per folder and the order `(no folder)` < A < B.
4. Idle-frame rebuild guard — fixed. `an_idle_frame_builds_the_bars_lookups_once` uses a `builds` counter, which is tiny test-only-purpose state in production code. It is acceptable: it counts rebuilds and asserts them across idle frames and a tab open. The p95 budget stays reported-only in `perf_load`, as before.

No new defect from the fixes.

VERDICT: accept

KANBAN-DONE Y-52
