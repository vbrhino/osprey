# R-28 implement r1

## Changed
- `src/ui/theme.rs`: `pub fn icon_label(ui, icon, name)` — glyph label, accessible name + hover text, takes clicks.
- `src/ui/conn_tree.rs`: lock "Read only", plugs "Connected" / "Not connected" (not "Disconnected": UAT `sees("Disconnect")` matches by substring).
- `src/ui/index_tree.rs`: caret "Collapse" / "Expand".
- Outside the listed files, needed for the tree-walk test (glyph-only nodes in the same window): `src/ui/app/view.rs` (session-bar lock "Read only"), `src/ui/filter_bar.rs` (funnel "Filter").
- `src/ui/app/tests/accessibility.rs`: test `the_profile_tree_names_its_lock_and_plugs_by_meaning` walks all button labels and label values; fixture profile now read-only. No glyph-only node.
- `key_tree.rs`, `explorer.rs`: no glyph-only labels found; unchanged.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (969 passed).
- UAT suite (command from brief): 8 passed.

## Open
- Index-tree caret name not covered by the kittest walk (needs an Elasticsearch link in the fixture).

KANBAN-DONE R-28
