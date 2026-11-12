# T-10 implement r1

## Changed
- `src/ui/tabs.rs`: `enum TabSource { Free, Table(TableQuery), Key(String), Index(IndexQuery) }`; `Tab.source` replaces `table`/`key`/`index`; accessors `table()`, `table_mut()`, `key()`, `index()`; `sync_table`, `open_table/key/index`, tests adapted.
- `src/ui/app/{details,follow,index_details,run,search,view}.rs`, `src/ui/app/tests/{accessibility,es,follow,index_tabs,redis,table_tabs}.rs`: call sites moved to accessors / `TabSource`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1265 passed).

## Open
- Added `Tab::index_mut()` beyond the four listed accessors (index filters/order are mutated at 5 sites; the alternative was a `match` on `tab.source` at each).
- No new test: the existing open-twice/sync tests cover the criteria; the enum makes "two kinds at once" unrepresentable.

KANBAN-DONE T-10
