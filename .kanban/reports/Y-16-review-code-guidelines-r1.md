# Y-16 review r1 — code-guidelines

fmt, clippy -D warnings, tests: clean. No `#[allow]` added.

Findings:
- src/ui/index_tree.rs:156-166 — hand-rolled row virtualisation (pitch, first/last from `ui.clip_rect()`), duplicating what key_tree does with `visible`; `+ 1` on `last` and the `as usize` casts of floats are unexplained magic — why it matters: the one place this arithmetic lives is untested directly; a comment on the overscan row would help. Taste-level, not a defect.
- src/ui/conn_tree.rs:149-152 — `scrolled.state.clamped_offset()` computed twice — compute once into a local.
- src/ui/{index_tree,key_tree,explorer}.rs tests — `in_panel_scroll` helper copied verbatim three times — move to one shared test helper (e.g. `ui/test_support`) to avoid drift.
- src/ui/conn_tree.rs:156-189 — `edge_hint(ui, view, top: bool)` bool flag selects between two parallel tuples; an enum or two small fns reads clearer. Taste-level.

No real defects in this facet.

VERDICT: accept
KANBAN-DONE Y-16
