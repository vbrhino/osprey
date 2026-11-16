# Y-26 review — test-coverage (r1)

`cargo test -q` passes (16 ui tests). All three ACs have a test that fails if the behaviour breaks:
- AC1: `a_scrolled_tree_pins_the_path_of_the_rows_on_screen` (no strip at top, strip after scroll, order db/caret/schema, one row, glyph colours). `the_pinned_path_names_the_headers_above_the_rows_on_screen` covers deepest-header choice with two databases.
- AC2: `clicking_a_part_of_the_pinned_path_scrolls_to_its_header` (both parts, row within 12 px of top).
- AC3: existing Y-16/edge-hint tests unedited; only test helpers changed (`frame_in` delegates to new `frame_at`).

Findings (minor, none a defect in the ACs):
- src/ui/explorer.rs:~858 — the filter-active schema branch pushes its own `StickyHeader` (`row.rect`), and no test scrolls a filtered list. A wrong rect there (e.g. a row rect from before `ui.indent`) would mis-pin or mis-scroll and nothing fails. Add a case: filter set, scroll, assert path + click.
- src/ui/conn_tree.rs:~121 — the pending `ScrolledTo` is removed on read, but no test scrolls away after the click. A regression that kept the target (snaps back every frame) passes, as the click test stops 3 frames after the click. Add: after the click, wheel down once and assert the list moves.
- src/ui/conn_tree.rs `sticky_path` — a one-level path (database header out of view, schema header still on screen) is never asserted; `enclosing` returning None is only hit via the first database. Low risk.

VERDICT: accept
KANBAN-DONE Y-26
