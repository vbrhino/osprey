# Y-28 — implement report (round 1)

## What changed

**`src/ui/explorer.rs`**
- `mark_kind(kind)` is now `pub(crate)`: the one map of glyph + tone per kind, used by the tree, the
  chips and — since this card — the palette.
- `pub fn Explorer::reveal(database, schema, kind, name)`: stores a `Reveal` wish, no
  `ExplorerAction`.
- `struct Reveal` (`database`, `schema`, `kind`, `name`, `scrolled`, `lit_from`) and
  `struct SchemaList` (the list a row is revealed in: contents, rows, spans, row height).
- The frames after the ask:
  - `show_database` and the `Other schemas` / `Hidden` headers are held open with
    `CollapsingHeader::open(Some(true))` while the wish is unspent — their id is derived inside
    `CollapsingHeader`, so it cannot be addressed from outside.
  - `show_schema` opens the schema's own `CollapsingState` (`open_branch`) and lights the kind the
    row needs: `frame.kinds` in the grouped view, `schema_kinds` in the filtered one.
  - `reveal_row` finds the row in the list, computes its offset from the fixed row heights
    (`branch_row_height`, times `spans` where a table's columns are open) and asks the panel to
    jump there once (`scroll_to_rect_animation`, `ScrollAnimation::none()`, `Align::Center`); a list
    that holds no such row spends the wish.
  - the row is painted in a fading accent band (`lit_row`) over `LIT_MS` = 2 s; `fade_reveal` ends
    the wish and asks for the frames the fade needs (`LIT_STEP_MS`).
- Test helpers: `Look.now_ms`, `Drawn.rects` + `Drawn::lit_in`.

**`src/ui/palette.rs`**
- its own `icon(kind)` map (`LIST`/`PLAY`) is gone; rows and everywhere-hit rows are laid out by
  `marked(ui, kind, text)`, which takes glyph and colour from `explorer::mark_kind` +
  `theme::tone_color`.
- `Alt+Enter` → new `PaletteAction::Reveal { schema, name, kind }` (`keys` now matches
  CTRL, SHIFT, ALT, NONE in that order — `consume_key` lets an unmentioned Alt through).
- the empty box's hint names the key: `table, view, procedure… · Alt+Enter shows it in the tree`.

**`src/ui/app.rs`**
- `apply_palette_action` routes `Reveal` to the explorer of the connection the tab on screen runs on,
  under the database that connection runs in; `show_search` asks for a repaint so the tree draws the
  frame that opens the branch.

**Tests**
- `src/ui/palette.rs`: `a_row_draws_the_glyph_and_the_colour_the_tree_gives_its_kind` (table, view,
  procedure, function), `alt_enter_asks_to_show_the_object_in_the_tree`,
  `the_hint_line_names_alt_enter`; three existing rows updated to the tree's glyphs.
- `src/ui/explorer.rs`: `a_revealed_row_is_opened_scrolled_to_and_lit` (1 000 tables, closed schema),
  `the_light_of_a_revealed_row_fades`, `a_revealed_row_lights_the_kind_its_schema_has_to_list`
  (filtered view, a view under a schema lighting tables alone),
  `a_revealed_schema_opens_the_group_it_waits_in` (`Other schemas`).
- `src/ui/app/tests/tree.rs`: `alt_enter_in_the_palette_shows_the_object_in_the_tree` — the palette's
  `Reveal` opens the schema and puts the last of 60 rows on screen; it fails when the scroll is
  removed.
- `src/ui/app/tests/catalog.rs`, `src/ui/app/tests/redis.rs`: the copied row glyph and hint string
  updated.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0 — 1677 lib tests pass, 6 ignored; the integration suites (uat, examples) pass.

The live SQL suite was not run: the card touches no query. The release-only sort perf test
(`model::sort::tests::a_million_number_rows_sort_in_under_a_second`) is `#[ignore]`d and was not run.

## Commits on `kanban/Y-28`

- `Y-28: one kind glyph map; Explorer::reveal opens, scrolls and lights a row`
- `Y-28: the palette's Alt+Enter reveals in the tree of its connection`
- `Y-28: the reveal opens the group a schema waits in; one test for it`

## Left open

- The reveal does not touch the tree's filter box: with a filter that misses the object, the branches
  open and the wish is spent without a highlight. Judged out of scope (the card's scope is the
  palette's key, not the filter); a reviewer may want the filter cleared instead.
- egui lands a scroll target two frames after it is set, so a reveal takes three frames
  (open → land → draw). The tests say so where they rely on it.
- The highlight colour is `ui.visuals().selection.stroke.color` (fill at 0.35, fading); no theme
  change was made, since `theme.rs` is outside the card's boundaries.

KANBAN-DONE Y-28
