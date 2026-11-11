# R-19 implement r2 (review rework)

## Changed
- `src/ui/tabs.rs`: key-tab comment back above its test; index-tab test asserts title, profile, `index`, tab count and select-on-reuse
- `src/ui/app/tests/es.rs`: two-link routing tests (command to own thread; `EsListFailed` reaches own tree only), re-click reruns the tab, local sort of hits, `send_es` on a SQL link and on a stopped thread
- `src/ui/app/tests/sort.rs`: `rows`, `rows_of`, `sort_qty`, `tab_order` made `pub(super)` for reuse

No production code changed.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (968 passed).

## Open
Nothing.

KANBAN-DONE R-19
