# T-10 review — test-coverage (r1)

`cargo test -q` passes. Only existing tests were edited, mechanically: field access became accessor or `TabSource`.

Criteria:
- No `.table`/`.key`/`.index` field on `Tab`: compiler-enforced, no test needed.
- Reopening a table, key or index focuses the existing tab: covered by `opening_a_browsed_table_again_focuses_its_tab_and_keeps_its_state`, `open_key_reuses_the_key_tab_of_its_connection_only`, `reopening_an_index_tab_keeps_its_search_filters_and_order`. All still assert the real behaviour.

Findings:
- src/ui/tabs.rs:~1257 (`open_key_reuses...`) — passes through `key()`, so it would fail if `open_key` stopped reusing the tab. Fine; no action.
- src/ui/tabs.rs (new accessors) — no direct test that `table()/key()/index()/table_mut()/index_mut()` return None for the other variants (e.g. a Key tab asked for `table()`). The `match` arms are trivial and the existing tests exercise the Free/Table/Index paths, so the risk is a wrong arm (e.g. `key()` returning on `Free`). Minor; optional one-line test per accessor.
- src/ui/app/view.rs filter-chip match (`TabSource::Free | TabSource::Key(_) => None`) — the rewritten chip-removal branch is UI-adjacent; covered indirectly by table_tabs/index_tabs chip tests. No finding.
- Out of facet, but a real defect in this card's commits: 43 stray `*-E` files (sed backup copies, e.g. `src/ui/app/run.rs-E`) are committed, ~700 KB of noise in the diff. They should be removed (`git rm`) before merge.

VERDICT: accept
KANBAN-DONE T-10
