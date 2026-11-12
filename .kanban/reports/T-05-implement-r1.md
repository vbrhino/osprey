# T-05 implement r1

## Changed
- `src/ui/tree.rs`: `TreeCtx`, `TreeAsk { Objects, Keys, Indices }`, `Tree::show(ui, &TreeCtx) -> Vec<TreeAsk>` (index-list request folded in), `Tree::databases()`.
- `src/ui/conn_tree.rs`: `TreeAction::Tree { profile_id, ask }` replaces `Explorer`, `OpenKey`, `OpenIndex`, `Kv`, `Es`; `show_profile` calls `tree.show`.
- `src/ui/key_tree.rs`: `KeyTree::kind_of(key) -> Option<&str>` + test (kind kept until `reset`).
- `src/ui/app.rs`, `app/connection.rs`, `app/panels.rs`, `app/view.rs`, `app/everywhere.rs`: `App.databases` and `App.key_kinds` removed; bar, search-everywhere and key click ask the link's tree.
- Tests: tree actions rewritten to `TreeAction::Tree`; app-level key-kinds test replaced by the `KeyTree` test; es bar test no longer seeds `App.databases`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1258 passed).

## Open
- `Tree::databases`, `TreeCtx`, `TreeAsk`, `KeyTree::kind_of` are public items not named in architecture.md (needed by the card scope).

KANBAN-DONE T-05
