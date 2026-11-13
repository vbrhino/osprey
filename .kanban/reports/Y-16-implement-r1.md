# Y-16 implement r1

## Changed
- `src/ui/conn_tree.rs`: removed fixed `TREE_HEIGHT` box; open tree draws into the panel's one scroll area; `ScrollStyle::solid()`; `edge_hints` (fade + caret up/down at edges); tests (fill to bottom for SQL 200 / ES 5,000 / Redis 100,000 with rows drawn < 200; bar + hints, hint gone at end).
- `src/ui/explorer.rs`, `src/ui/key_tree.rs`: inner `ScrollArea` removed; key tree culls by clip rect.
- `src/ui/index_tree.rs`: `show_rows` scroll area replaced by clip-rect culling (still virtualised).
- Tree unit tests wrap the tree in a scroll area (`in_panel_scroll`), as the panel does.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.

## Open
- Tree filter boxes scroll with the content (visible above their list, not pinned).
- UAT PNG not rendered by me; overseer to check.
- Bar detection in test matches solid handle width (6.0).

KANBAN-DONE Y-16
