# Y-20 review — test-coverage, round 1

Ran `cargo test -q`: all pass (1596 lib tests, explorer 16 kittest-style).

Criteria coverage:
- glyph + colour per kind (db, schema, 4 headers, table/view/proc/func row): `every_node_kind_carries_its_glyph_in_its_colour` asserts exact (glyph,colour) then (name,text colour) per row. Fails on a wrong glyph, tone, order or coloured name. OK.
- starred: star (accent) -> glyph -> name asserted in Favorites branch; `panels.rs` asserts the label string in the app. OK.
- current db strong, glyph keeps kind colour: covered; non-current gets plain text colour via the first test. OK.
- row heights: Y-16 virtualisation tests unedited (only shared helpers changed). OK.
- `ALL` count 43: updated test. OK.

Findings:
- src/ui/explorer.rs:342-346 — database with a state (`Sales (OFFLINE)`) is built via the new `Cow` display path, but no test draws a non-ONLINE database. A bug that drops the glyph/strong on that branch, or the suffix, goes unseen — low risk, the old path was equally untested.
- src/ui/explorer.rs:869 — `name_of`/`MARKS` is pub production code that every test helper depends on, but has no direct test; a missing glyph in `MARKS` only shows up indirectly as a lookup panic. Acceptable, minor.
- src/ui/explorer.rs:1925-1948 — colour assertions use the dark theme only; no check under light theme (`tone_color` is theme-independent, so a light-theme contrast regression is not caught). Minor, outside the card's criteria.
- A starred view (object_label with `ObjectKind::View` + star) is not asserted; the starred test only covers a table in Favorites. Low value: same code path (`labelled`).

No criterion lacks a failing-capable test; no test is vacuous.

VERDICT: accept
KANBAN-DONE Y-20
