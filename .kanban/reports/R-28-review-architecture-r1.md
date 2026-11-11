# R-28 review — architecture, round 1

Checked `git diff build...HEAD`; fmt, clippy `-D warnings`, `cargo test -q` all pass (969 passed).

- src/ui/theme.rs:129 — `icon_label` always uses `Sense::click()`, but only the index_tree caret toggles. Lock, plug and funnel become focusable, clickable no-op widgets (extra tab stops, click affordance, AccessKit exposes them as clickable). Over-general helper; the caret case could add its own sense, or the helper could take no sense and the caret call site wrap it. Minor.
- src/ui/theme.rs:129 — `icon_label` is not in `.kanban/architecture.md` (Interfaces, next to `icon_button` at ~line 1088). The card is said to implement exactly the listed public signatures; the new `pub fn` is undocumented there. Add the signature (overseer-owned doc).
- src/ui/app/view.rs:720, src/ui/filter_bar.rs:80 — outside the card's Scope list (conn_tree, index_tree, key_tree, explorer). Both are glyph-only labels, so the acceptance ("no glyph-only node") needs them, and the change is one line each. Note the scope drift; not a defect. key_tree.rs and explorer.rs have no glyph-only labels (all carry text), so no change there is correct.
- src/ui/app/tests/accessibility.rs:84 — shared fixture flipped to `read_only = true` (`stored_profile(Environment::Test, true)`). Other tests on this fixture now run on a read-only profile; passing, but it changes coverage silently. Acceptable; a dedicated fixture would be cleaner. Taste.
- Threading rules: untouched. No new abstractions beyond the one helper.

VERDICT: accept

KANBAN-DONE R-28
