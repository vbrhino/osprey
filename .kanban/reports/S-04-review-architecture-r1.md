# S-04 — review: architecture (round 1)

Scope checked: `git diff build...HEAD` (3 commits). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (1004 passed).

Interfaces used as fixed: `IndexQuery::console(types)`, `cycle_order`, `operators`, `show_filter_bar(.., Some(&mut search))`, `Tab.index`, `IndexTree::fields`. No new trait, generic or public type outside `src/ui/app/`. `app.rs` grows by 6 lines (field, init, two event hooks, `mod search`). Threading holds: `ListFields` and the search go through `send_es`/`run` (mpsc send, never blocks); the DB/ES thread keeps the client.

## Findings

- `tests/uat/support.rs:181-229` — outside the card's boundaries (`src/ui/app/**`, `app.rs`, `tests/uat/es.rs`). It adds `scroll_until` and `click_hint`, shared UAT harness helpers. The UAT scenario needs them and they change no behaviour, so this does not block. The overseer should still record the boundary widening on the card, or fold it into the brief.
- `src/ui/app/search.rs:17-25` + `src/ui/app.rs:167` — `IndexFields` is a second mapping cache next to `IndexTree.fields`. The architecture says the types are "kept per link" (the tree). The cache has its own id space (`1 << 63`) and is forgotten on `Connected` instead of being dropped with the link. The cause is upstream: `IndexTree` has no public way to ask for an index's fields without expanding the node, and `index_tree.rs` is out of scope. So this is a workaround, not over-engineering. Because the app cannot see the tree's `Loading` state, opening an index whose node is expanding sends a duplicate `ListFields`, which is harmless. Follow-up card: `IndexTree::request_fields(&mut self, index) -> Option<EsCommand>` would remove `IndexFields` and the id offset.
- `src/ui/app/search.rs:157-169` — `sort_index_tab` runs `console` once to validate and then again inside `run_index_query`. It would be simpler to validate inside `run_index_query` and restore the previous order on error. Minor; it does not block.

VERDICT: accept
KANBAN-DONE S-04
