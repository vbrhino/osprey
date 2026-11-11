# R-06 review — code-guidelines, round 1

fmt, clippy `-D warnings`, tests: all clean. No `#[allow]`, no dead code.

- src/ui/history.rs:124-135 — star button re-implements `icon_button` (`ui.button(..).on_hover_text(name)` + `widget_info(labeled(Button, ..))`) — duplicated logic; if `icon_button` changes, the star drifts. Minor taste: a shared helper taking `impl Into<WidgetText>` (or a `name_button(response, name)` fn in theme) would keep one copy. Not a defect.
- src/ui/tabs.rs:18-21,372 — `ADD = "+"` goes through `icon_button`, which is for glyph icons (doc says "showing only `icon`"); works, but the name/doc of the helper slightly misdescribes this use. Taste only.

No real defects in this facet.

VERDICT: accept

KANBAN-DONE R-06
