# Review Y-16 — architecture, round 1

Checked: `git diff build...HEAD` (conn_tree, explorer, index_tree, key_tree); fmt, clippy -D warnings, tests all pass.

- Scope: only the four `src/ui/*` files change; no Cargo.toml / lib.rs / mod.rs; no public signature changes. `Tree::show` has one caller (`conn_tree::show_profile`), now inside the single scroll area of `show_tree`. Threading untouched.
- Nested scroll areas removed in explorer, index_tree, key_tree and the fixed `TREE_HEIGHT` box. Virtualisation kept via `ui.clip_rect()` (index_tree row window, key_tree `visible` range); the 100,000-key test asserts rows drawn < 200.
- No traits, generics or extra abstractions; `edge_hints` / `edge_hint` are private, two small fns.

Findings: none actionable.

VERDICT: accept

KANBAN-DONE Y-16
