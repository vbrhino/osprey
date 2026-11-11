# R-28 review — code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass.

Findings:

- src/ui/theme.rs:130 — `icon_label` always uses `Sense::click()`, so the static lock, plug and funnel glyphs become clickable, focusable widgets (AccessKit: clickable, tab stop, pointer feedback). Only the caret toggles. Taste-level, not a defect; fix if cheap: take the sense from the caller, or add a non-clickable variant.
- src/ui/theme.rs:130-132 — `on_hover_text(name)` before `widget_info`: fine. No dead code, no clones, no `#[allow]`.
- src/ui/conn_tree.rs:191-195 — `if open { icon_label(..) } else { icon_label(..) }` duplicates the call; `let (icon, name) = if open {..} else {..}; theme::icon_label(ui, icon, name);` is flatter. Taste.
- src/ui/key_tree.rs, src/ui/explorer.rs — in the card's scope list but unchanged. The glyph usages there (`STAR`, `COPY`) are all followed by text, so no glyph-only node remains. Acceptable.
- Extra edits outside the scope list (view.rs read-only chip, filter_bar.rs funnel) are the same glyph-only class; consistent with the story.

No real defects in this facet.

VERDICT: accept

KANBAN-DONE R-28
