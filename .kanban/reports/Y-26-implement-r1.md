# Y-26 — implement, round 1

Sticky path at the top of the left panel: the object tree records the header rows it lays out, the
connections panel paints the path of the deepest one the list has scrolled past over the top of its
scroll area, and clicking a part scrolls back to that header.

## Commits on `kanban/Y-26`

- `e240d53` — the recording in the tree and the painted strip in the panel
- `0790413` — tests for the pinned path, the header it follows, and the click that scrolls back
- `92eda8f` — naming of the path levels

## Changed

| File | What |
|---|---|
| `src/ui/explorer.rs` | `StickyHeader` (private): one header row a frame laid out — its label, its rect, and whether it is a database or a schema. `StickyLevel` / `StickyPath` (public): a level of a pinned path and the path from a database down to one header, with `StickyPath::rect` for its deepest level. `Explorer::headers` is emptied by `show` and filled by `show_database` and both branches of `show_schema`; `Explorer::take_sticky_paths` pairs every schema header with the database header laid out above it and nearest to it — a header response only comes back once its children are drawn, so a database is recorded *after* its schemas — and hands the panel one path per header. Taking empties the list, so a tree that draws no frame has no path to pin. `branch_row_height` is `pub(crate)`: the strip is as tall as a branch row. |
| `src/ui/conn_tree.rs` | After the `ScrollArea`: `pinned_paths(links)` takes the paths of every object tree in the panel and `sticky_path` paints the one whose deepest header lies above the clip top — a strip in `visuals().panel_fill` with a bottom line in `window_stroke`, drawn on the panel painter over the scroll area, no row in the layout. Its parts are the header rows' own labels, so the glyphs keep their Y-20 colours, separated by `CARET_RIGHT` in the weak colour; each part senses clicks. A click stores the header's rect in egui data (`ScrolledTo`); the next frame's scroll area applies it with `scroll_to_rect_animation(rect, Align::TOP, ScrollAnimation::none())`, which puts that header's row at the top of the panel. Test helpers: `Drawn.runs` (the colour of every painted text run), `Drawn.strips` (the painted strip rects), `Drawn.below`, `frame_at` (a frame time — egui's scroll physics keep a wheel notch's momentum for hundreds of frames without one), `wheel`, `scroll_down`, `answer_two_databases`. |

## Tests added

- `a_scrolled_tree_pins_the_path_of_the_rows_on_screen` — 500 tables scrolled into the list: one
  strip covers the first row of the panel and no more, it reads `Sales › CARET › dbo` on one line,
  the database glyph carries `Tone::Keyword` and the schema glyph `Tone::Variable`; with the headers
  on screen no strip is drawn at all.
- `the_pinned_path_names_the_headers_above_the_rows_on_screen` — two open databases, the second one
  a 500-row list: the pinned path is `Payroll › dbo`, and neither `Billing` nor its `public` schema
  is pinned. Catches a path that follows the first header that scrolled out of view instead of the
  deepest one the rows sit under.
- `clicking_a_part_of_the_pinned_path_scrolls_to_its_header` — clicking `Sales` lands its row at the
  top of the panel and pins nothing; clicking `dbo` lands its row there and leaves only the database
  pinned. Catches every part scrolling to the same (deepest) header.

Both mutations tried were caught: `max_by` → `min_by` in the path selection fails tests 1–3, and
scrolling every part to the deepest header fails test 3.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt --check` — clean
- `cargo clippy --all-targets -- -D warnings` — clean
- `cargo test -q` — 1656 passed, 0 failed, 6 ignored (lib, +3 new); integration suites 3 / 3 / 2 / 7 /
  16 passed, live suites ignored
- live SQL suite not run: the card adds no query, the rows come from Y-24's per-database contents list
- `PERF_ONLY=explorer_10k cargo run --release --example perf_frames` — p95 0.3 ms against a 4 ms
  budget, ok
- the release-only sort perf test was not touched and did not fail in this run
- the Y-16 tests (`a_long_tree_fills_the_panel_down_to_its_bottom_edge_and_stays_virtualised`,
  `a_list_longer_than_the_panel_shows_its_bar_and_hints_where_it_continues`) pass unedited: the strip
  is painted over the scroll area and adds no row

## Left open

- The strip paints over the top row of the list, which is what "no layout change" asks for; the row
  it covers is partly hidden while the path is pinned.
- The path holds the database and schema only. The `Favorites`, `Other schemas` and `Hidden` grouping
  headers and the profile/folder level are not levels — the card puts the profile/folder level out of
  scope.
- Redis and Elasticsearch trees record no headers, so nothing is pinned for them (breadcrumbs for
  those engines are out of scope on the card).
- No `Sticky path` preference: the Preferences table in the architecture adds it with Y-29, so the
  bar is always on for now.
- A tree that drew no frame gives no path, so a collapsed profile cannot pin last frame's rects. Not
  covered by its own test: collapsing the profile shrinks the content, the scroll area clamps to the
  top and the bar is gone either way.

KANBAN-DONE Y-26
