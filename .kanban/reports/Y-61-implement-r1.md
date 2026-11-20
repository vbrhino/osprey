# Y-61 — implement report (round 1)

Branch `kanban/Y-61`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-61`.
Commits: `Y-61: speed search over the objects the tree has listed`, `Y-61: tests for the tree speed search`.

## What changed

| File | Change |
|---|---|
| `src/ui/palette.rs` | `rank` is generic over a new `Searched` trait (`name()`/`schema()`, implemented for `CatalogObject` and `DbObject`), so the tree ranks its loaded `DbObject`s with the same ranking. Tiebreak extended with `.then(name)` after schema. A query holding a `.` now matches `schema.name` (split at the last `.`, schema part prefix-matches the schema, name part ranks the name) — the palette gets that too. New `matched_span(query, schema, name)` returns the byte range of the name the query hits. |
| `src/ui/explorer.rs` | `reveal` takes the matched span (`Option<Range<usize>>`) and draws it on `theme::bracket_fill()`; `Reveal` carries it. New `clear_reveal()` (drop the ask when a query hits nothing) and `loaded_objects(current)` (the objects of every listed database, current database first). `object_label` now takes the span instead of the filter text; `matched_of` picks the reveal's span, else the filter's. `find_ignore_case` is `pub(crate)` for `palette::matched_span`. The object filter box carries the tooltip `type to find`. |
| `src/ui/conn_tree.rs` | `Ctx.active` (the connection the tab on screen runs on). `Panel` keeps `tree_active` (set by a press inside the panel, cleared by a press outside), `scope` (the profile whose rows the last press landed on) and `SpeedSearch { query, hits, at, ranks }` with `Hit { database, schema, kind, name, matched }`. Keys are taken before the tree is drawn — typed text, Backspace, Esc, Enter/F3/Down, Shift+Enter/Shift+F3/Up (wrapping) — only while tree-active, no `TextEdit` has focus and an object tree is in scope. Ranking runs on query change only; the current hit is shown through `Explorer::reveal` (no second reveal path). Overlay at the bottom of the panel: `⌕ query  n / m`, or `no match in loaded databases — Ctrl+Shift+F searches all`. `show_profile` returns the area its rows take, which is how a click picks the scope link. |
| `src/ui/app.rs` | wiring only: the palette's `Reveal` passes `None` as the matched span. |
| `src/ui/app/view.rs` | wiring only: hands `active` (the tab's connection) to `conn_tree::Ctx`. |

## Tests

`src/ui/palette.rs` — `equal_names_rank_by_name`, `a_dotted_query_names_the_schema_and_the_name`,
`a_query_marks_the_letters_of_the_name_it_hits`.

`src/ui/conn_tree.rs` (panel frames through the real panel):
`typing_in_the_panel_lights_the_hit_and_marks_the_letters_it_hit`,
`enter_walks_the_hits_and_wraps_at_both_ends`,
`the_current_database_comes_first_and_a_dot_names_the_schema`,
`the_search_runs_on_the_connection_last_clicked_in_the_tree`,
`esc_ends_the_search_and_a_query_hitting_nothing_lights_nothing`,
`one_keystroke_ranks_once_however_many_frames_draw_the_search` (10 000 loaded objects, `search.ranks`
counter: one ranking per keystroke, none for the frames that only draw).

`src/ui/app/tests/speed_search.rs` (egui_kittest, new module):
`typing_in_the_tree_after_a_click_finds_the_object`,
`typing_with_the_editor_focused_does_not_search_the_tree`,
`typing_after_a_click_in_the_grid_does_not_search_the_tree`,
`typing_in_a_box_of_the_panel_does_not_start_a_search`.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Clean: fmt and clippy silent, `2060 passed; 0 failed; 6 ignored` in the lib plus every integration
binary ok. The release-only sort perf test did not fail in this run. The live SQL suite was not run:
the card changes no query — the tree speed search only ranks what the existing `Node::Contents`
answers already loaded.

## Notes and open points

- The `type to find` tooltip is asked for only while the filter box is hovered. Registering it in every
  frame makes egui keep state per box, which pushes the per-row cost in
  `the_panel_takes_no_block_per_connection_row_it_draws` over its pinned 425 blocks (measured 430).
- `SpeedSearch::ranks` exists to make "one ranking per keystroke, not one per frame" testable; it is
  the counter the card's perf criterion asks for.
- The matched span lives as long as the reveal: it fades with the row's light over `LIT_MS`, like the
  palette's reveal. Moving to another hit relights the new row.
- Frame p95 is not measured by a test; the allocation budgets in `app/tests/frame_alloc.rs` still pass
  and the counter test covers the ranking cost.
- Redis, Elasticsearch and Pulsar trees are out of scope: `speed_scope` only accepts a link whose tree
  is an object tree, so typing in a Redis tree starts nothing.

KANBAN-DONE Y-61
