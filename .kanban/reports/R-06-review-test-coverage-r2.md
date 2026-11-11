# R-06 review — test-coverage, round 2

Re-ran `cargo test --lib -- accessibility icon_button` (private target dir): 3 passed.

Round-1 findings:
- Vacuous walk / names unasserted — fixed: `every_icon_button_of_the_window_carries_its_name` requires all 8 names (`NAMED`) in the tree and no glyph-only label.
- Connected-bar gear untested — fixed: fixture holds an open link, so the "Not connected" gear is gone and `get_by_label("Settings")` (unique match) hits the connected-bar gear.
- Star states untested — fixed: log has a starred and an unstarred row; `Favorite` and `Remove favorite` both required.
- Settings window proxy `New` — fixed: asserts a `Window` node labelled `Settings`.
- Role not checked in `icon_button` test — fixed: `get_by_role_and_label(Role::Button, "Settings")`.

New defects from the fixes: none found. (The `settings_open` assert was dropped; the Window-node assert covers the same behaviour.)

VERDICT: accept
KANBAN-DONE R-06
