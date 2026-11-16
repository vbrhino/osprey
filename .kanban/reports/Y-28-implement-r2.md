# Y-28 — implement report (round 2)

Rework of the r1 review findings. The r1 behaviour (one glyph map, `Explorer::reveal`, Alt+Enter)
was already on the branch; this round fixes what the reviews named.

## Fixed

**test-coverage (rework)**
- `src/ui/app/tests/tree.rs` — `alt_enter_in_the_palette_shows_the_object_in_the_tree` now drives the
  real path: Ctrl+P, the object typed, Alt+Enter through `show_panels` + `show_search`; asserts the
  palette closed (`pay.t059` gone — the palette names rows `schema.name`, the grouped tree names
  them bare), the row on screen, and the highlight band over it (`panel_rects` + `near`, colour read
  from the context so the fade's rounding is tolerated). `TABLES`/`LAST_TABLE` replaced by
  `tables(60)`; helpers `panels_and_search`, `panel_rects`, `near`, `shown`, `alt_enter` added;
  `catalog::ctrl_p`/`catalog::typed` are now `pub(super)` instead of duplicated.
- `src/ui/palette.rs` — `alt_enter_asks_to_show_the_object_in_the_tree` also asserts the palette draws
  nothing after the key: `Reveal` in `keeps_palette` now fails there and in the app test.
- `src/ui/explorer.rs` — four new tests, each mutation-checked:
  - `a_revealed_row_lights_the_kind_the_grouped_view_lists` (grouped branch of `light_revealed_kind`)
  - `a_revealed_table_lights_the_tables_chip_of_its_schema` (AC's Tables chip, after the user
    switched it off)
  - `a_revealed_schema_opens_the_hidden_group` (the `Hidden` header, separate code from `Other`)
  - `a_branch_collapses_again_once_its_row_was_revealed` (the `scrolled` rule)
  - `a_reveal_the_answer_cannot_hold_is_spent` (a wish that can never land)
  - `reset_forgets_loaded_nodes_pending_requests_and_a_reveal` (one assertion in the existing reset
    test, for the reveal a dropped connection leaves behind)

**code-guidelines (accept)**
- `src/ui/palette.rs` `marked` takes `&str` and appends the space as its own run: no
  `format!(" {text}")` per row per frame.
- `src/ui/explorer.rs` — `show_schema` opens the branch and lights the chip only while
  `!wish.scrolled`, like the database and group headers already did: the user can collapse a schema
  again while its light fades, and the `(database, schema)` clone is not made every frame for 2 s.

**architecture (accept)**
- `src/ui/explorer.rs` `spend_reveal_of(&Node)`, called from `show_database`: a wish whose schema is
  not in the contents answer, is hidden by the tree's filter, or whose contents failed, is spent —
  the database header is no longer held `.open(Some(true))` forever, so the user can still close it.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0 — 1682 lib tests pass, 6 ignored; the integration suites (uat, examples) pass.

Mutation checks run (each reverted after): `Reveal` in `keeps_palette`, the scroll removed, the
`!scrolled` gate removed, `spend_reveal_of` removed, the `Hidden` header not forced, the grouped chip
not lit, the filtered chip not lit, `lit_row` not painted — each fails exactly the test that names
it.

No query touched, so the live SQL suite was not run. The release-only sort perf test
(`model::sort::tests::a_million_number_rows_sort_in_under_a_second`) is `#[ignore]`d and was not run.

## Left open

- The app's `ctx.request_repaint()` after a `Reveal` is **not** covered. A test that drives its own
  frames cannot see a repaint ask: egui 0.37 exposes it only through
  `Context::set_request_repaint_callback`, and that fires from egui's own internals (the palette's
  cursor blink) — with the call removed the assertion still passed, so the assertion was dropped
  rather than kept as decoration. The behaviour it protects is covered: the reveal lands in the
  frames the test drives.
- A reveal whose schema the tree's filter hides is now spent instead of sticking the branch open, but
  it still shows no highlight. That branch of `spend_reveal_of` is untested; clearing the filter on
  reveal is a product call the card does not make.
- The early returns of `PaletteAction::Reveal` in `src/ui/app.rs` (no active tab, no current
  database, no explorer for the connection) stay untested, as the reviewer judged them low risk.
- `.kanban/architecture.md` §"Object tree views" does not list `PaletteAction::Reveal` or
  `Explorer::reveal`. Drift only; that file is outside the card's boundaries, so it was not touched.

## Commits on `kanban/Y-28`

- `e41d6b3`, `b4a85fa`, `990f566` (round 1)
- `995ae45 Y-28: review r1 — the wish is spent when it cannot land, the branch is the user's once the row is found, and the reveal is driven from the Alt+Enter key`

KANBAN-DONE Y-28
