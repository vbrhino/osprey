# S-03 implement r1
- `src/ui/tabs.rs`: `Tab.index: Option<IndexQuery>`; `open_index` builds `IndexQuery::new`, editor = its console text, reopen matches on `query.index`; `sync_table` also detaches `index` when the editor differs from the console text; tests added/updated.
- `src/ui/index_tree.rs`: `IndexTree::fields(index)`; test added.
- `src/ui/app/tests/es.rs`: caller test follows new `Tab.index` type and generated request text.
- Verify: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green.
- Open: none. `sync_table` is called by app/view.rs, so index detach runs per frame without new wiring.

KANBAN-DONE S-03
