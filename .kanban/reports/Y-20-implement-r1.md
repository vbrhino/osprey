# Y-20 implement r1

## Changed

- `src/ui/icons.rs`: `FOLDER_SIMPLE` `\u{E25A}` (a schema) and `TERMINAL` `\u{E47E}` (a procedure),
  both in `ALL`; `all_holds_every_icon_const` now counts 43. `every_icon_glyph_is_in_phosphor` and
  `each_icon_glyph_is_drawn_from_phosphor` (theme.rs, unedited) pass with them, so the shipped
  subset carries both codepoints.
- `src/ui/explorer.rs`:
  - `labelled(ui, glyph, tone, name, starred, strong) -> WidgetText` — one `LayoutJob`, one `Body`
    font: `[star] [glyph] [name]`. Star in `selection.stroke.color`, glyph in
    `theme::tone_color(tone)`, name in `visuals().text_color()` or `strong_text_color()` when the
    database is the current one (egui 0.37 `strong` is a colour, not a heavier face — same as the
    old `RichText::strong()`). `MARK_GAP` (was `STAR_GAP`) between the parts.
  - `mark(kind) -> (&'static str, Tone)` is the map: Table→TABLE/Ident, View→EYE/Key,
    Procedure→TERMINAL/Str, Function→FUNCTION/Number. Used by the branch header and its rows.
  - Every node kind goes through `labelled`: database (DATABASE/Keyword, strong when current),
    schema (FOLDER_SIMPLE/Variable), the four branch headers, table and view rows via
    `object_label(ui, kind, name, starred)`, procedure and function rows. Columns stay as they are.
    `database_label` is gone; the state suffix (`Sales (RESTORING)`) rides on in a `Cow`.
  - `pub const MARKS` + `pub fn name_of(text)` — the six kind glyphs, and what a painted label says
    without them. Tests and the perf scenario look a row up by its name; one place holds that.
  - Tests: `Drawn` now records each painted label as `{ name, rect, parts }` where `name` is the
    galley text with the kind glyphs left out and `parts` are the job's sections with their colours
    (`Color32::PLACEHOLDER` resolved through `TextShape::fallback_color`); `frame` = `frame_with(…,
    current_db, …)`. No test body changed. New: `every_node_kind_carries_its_glyph_in_its_colour`
    (four branches × database, schema, branch header, object row: glyph text, glyph colour, name in
    the text colour), `a_starred_table_row_reads_its_star_then_its_glyph_then_its_name`,
    `the_current_database_is_drawn_strong_and_keeps_the_colour_of_its_glyph`.
- Outside the stated boundary, because the glyph now lives inside the name's galley
  (`"\u{e1de}Sales"` is one painted text) and those helpers look rows up by exact text — no test
  body and no behaviour changed:
  - `src/ui/conn_tree.rs` tests: `Drawn::rect` also matches `name_of(text)`; one `use`. The two Y-16
    tests there (`a_list_longer_than_the_panel_shows_its_bar…`,
    `a_long_tree_fills_the_panel_down_to_its_bottom_edge…`) are byte-identical; their `long_panel`
    helper clicks `Sales`/`dbo`/`Tables` in the object tree, which is what needed the lookup.
  - `src/ui/app/tests/mod.rs`: `names` and `text_center` also match past the kind glyph.
  - `src/ui/app/tests/catalog.rs`: `tree_text` likewise.
  - `src/ui/app/tests/panels.rs`: `a_starred_table_shows_its_star_in_the_tree` asserts the row is
    one label `STAR + TABLE + "Invoice"` (was `STAR + "Invoice"`) — the card's own ordering.
  - `examples/perf_frames.rs`: the object-tree scenario installs `theme::install(ctx)` (its harness
    had no Phosphor, so the DATABASE glyph panicked `No glyph for U+E1DE`; the app scenarios already
    install the theme) and `click` matches past the glyph.

## Verification

`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` — green:
1627 passed, 0 failed, 175 ignored. `a_million_number_rows_sort_in_under_a_second` is in the ignored
set for this debug run, so it did not fail.

Mutation checks, each reverted:

- View's tone Ident instead of Key → `every_node_kind_carries_its_glyph_in_its_colour` fails.
- `strong` ignored in `labelled` → `the_current_database_is_drawn_strong…` fails.
- Star drawn in the text colour → `a_starred_table_row_reads_its_star_then_its_glyph_then_its_name`
  fails. The same test compares the whole ordered section list, so any reorder of star/glyph/name
  fails too.

## Open

- The five helper files listed above: the brief put them out of bounds, but a name and its glyph are
  one galley now, so every test that finds a tree row by exact painted text had to learn to look
  past the glyph. `MARKS`/`name_of` are `pub` in `explorer.rs` for that (a `#[cfg(test)]` item is
  invisible to `examples/`). If the reviewers want them private, the alternative is a copy of the
  six-glyph list in each of the three test modules and the example.
- The root `Databases` header and the `★ Favorites` header carry no kind glyph — the map in
  architecture.md names none for them. Say the word if they should.
- `labelled` takes one argument more than the brief's example (`strong`) so the current database
  keeps its strong name through the same helper; the map itself is unchanged.

KANBAN-DONE Y-20
