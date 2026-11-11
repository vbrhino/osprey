# R-06 review — architecture (r1)

Checked: `git diff build...HEAD`; fmt, clippy -D warnings, tests all green (888 passed).

Findings:
- src/ui/history.rs:~128 — star button re-implements the `icon_button` body (`ui.button(..).on_hover_text(name)` + `widget_info`) inline, with a comment admitting it. Small duplication (3 lines) forced by the state-coloured glyph; `icon_button` takes `&str`. Acceptable; a `WidgetText`/`impl Into<WidgetText>` icon param would remove it, but that deviates from the signature in architecture.md:1090. No change needed.
- src/ui/tabs.rs:18 — `NEW_TAB` button (`+`) goes through `icon_button`, and "Remove favorite"/"Favorite" names are fine; `ADD` ("+") is not private-use, so it is outside the test's glyph check but harmless. No action.

Scope/signature: `icon_button(ui: &mut Ui, icon: &str, name: &str) -> Response` matches architecture.md:1090. Only `src/ui` files touched plus the new test module registered in `tests/mod.rs`; no Cargo.toml/lib.rs/mod.rs change. No threading or channel impact. No extra abstractions. No remaining icon-only buttons found in src/ui outside the helper.

No actionable defects.

VERDICT: accept
KANBAN-DONE R-06
