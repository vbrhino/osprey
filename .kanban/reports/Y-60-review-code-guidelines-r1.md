# Y-60 review — code-guidelines (r1)

Checked: fmt clean, clippy `-D warnings` clean, `cargo test -q` all green (2047 passed).

Findings:
- src/ui/explorer.rs:977,1006,1062,1074 — `let starred`/`let recent`/`let group` bind a `CollapsingHeader` response, and the first two shadow same-named fn parameters (`starred: &[TableRef]`, `recent: &[RecentObject]`) with an unrelated type — nit: name them `header` to avoid confusion. Not a defect.
- src/ui/explorer.rs:994,1016,1071,1091,1151 — `theme::clickable(..)` result discarded; works (cursor is set as a side effect), no dead code. Nit only.
- No `#[allow]`, no needless clones or allocations added; no dead code (`icon_label` still used by index_tree/topic_tree carets; `glyph` used by conn_tree).

VERDICT: accept
KANBAN-DONE Y-60
