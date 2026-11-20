# Y-61 — implement report (round 2)

Branch `kanban/Y-61`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-61`.
Round 2 commit: `3c571d0 Y-61: current database first in loaded_objects, and the tests the review asked for`.

## Code change

`src/ui/explorer.rs` — `loaded_objects` (finding 6). The doc said "the database `current` queries run
in first and the rest in the order the server listed them"; the code rotated the list, so `[A, B, C]`
with current `B` came back `B, C, A`. Now the current database is moved to the front and the rest keep
the server's order. The speed search's first hit can change with it: a table in a database listed
before the current one no longer outranks one listed after it.

## Tests added or fixed, per finding

| # | Finding | What landed |
|---|---|---|
| 1 | Shift+Enter proves no direction | `PAA` fixture now lists 4 tables, `paa5` hits 3. `enter_walks_the_hits_and_wraps_at_both_ends` walks Enter, Enter, Enter (wrap), Shift+Enter (wrap back), Shift+Enter and asserts the counter **and** the lit row at every step: 1/3 51 → 2/3 52 → 3/3 53 → 1/3 51 → 3/3 53 → 2/3 52. Mutation check: `MOVES` Shift+Enter `-1`→`+1` fails it. |
| 2 | hit → no-hit without Esc | test renamed `a_query_that_stops_hitting_lets_go_of_the_row_and_esc_ends_the_search`: `paa5` (lit asserted) then `z` with no Esc — asserts `NO_MATCH`, `!lit_at(GBVPAA51)` and `marks.is_empty()`; Esc after that. Mutation check: dropping `clear_reveal` from `SpeedSearch::show` fails it. |
| 3 | Backspace untested | `backspace_shortens_the_query_and_an_empty_one_ends_the_search` (`paa51` 1/1 → Backspace → 1/3 → Backspaces to empty: no overlay, no lit row) and `esc_and_backspace_are_taken_only_while_a_search_runs`: `Drawn` now carries the input events the panel left over (`frame_pane` reads `ui.input` after the panel is drawn), so the test asserts Esc/Backspace stay in the input with an empty query and are gone once a query runs. Mutation check: removing the empty-query guard fails it. |
| 4 | Enter never sent in the perf test | `one_keystroke_ranks_once…` now sends Enter and Shift+Enter after the typed frames; `ranks` must still be 2. |
| 5 | perf AC, frame cost | new budget test `a_frame_drawing_the_tree_search_costs_nothing_per_object_it_hit` in `src/ui/app/tests/frame_alloc.rs`: one connection, 10 000 listed tables, tree opened to its rows and jumped deep by the reveal, then the same list counted with the search running and after Esc — same rows, same pinned headers. Measured 190 blocks over 10 frames, pinned at `SEARCH_BLOCKS = 400`. Mutation check: ranking every frame costs ~200 000 and fails it. |
| 6 | `loaded_objects` untested, order wrong | code fixed (above) + `loaded_objects_lists_the_current_database_first_and_the_rest_as_the_server_listed_them`: `[A,B,C,D]` with D never expanded → current `B` gives `B, A, C`; `None` and an absent current give `A, B, C`. Mutation check: back to `rotate_left` fails it. |
| 7 | `active` fallback and the no-object-tree guard | `a_click_on_the_panels_empty_space_searches_the_connection_the_tab_runs_on` (two connections open, click on empty panel space → the tab's connection is searched) and `typing_in_a_tree_that_lists_no_objects_starts_no_search` (the link's tree swapped to `Tree::new(Kind::Redis)` → no overlay, no counter). |
| 8 | tooltip and the tree's own filter box | `the_object_filter_box_hints_at_the_speed_search` (hover, 40 still frames for egui's 0.5 s tooltip delay, assert `type to find`) and `typing_in_the_object_filter_box_filters_rows_and_starts_no_search` (click the box inside the tree-active panel, type: rows filtered, no overlay). |
| 9 | half-typed qualified names | `a_half_typed_qualified_name_hits_the_schema_or_the_name` in `src/ui/palette.rs`: `dbo.` hits the schema's objects and `matched_span` is `None`; `.paa` hits the name in every schema and marks `3..6`. |
| 10 | editor test redundant | `typing_with_the_editor_focused_does_not_search_the_tree` now also asserts the editor's own text took `paa5`, so it tests "the editor owns the keys" while the grid test keeps testing "a click outside the panel hands the panel's keys back". |

Files touched this round: `src/ui/explorer.rs`, `src/ui/conn_tree.rs`, `src/ui/palette.rs`,
`src/ui/app/tests/speed_search.rs`, `src/ui/app/tests/frame_alloc.rs`.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

fmt and clippy silent; `2069 passed; 0 failed; 6 ignored` in the lib (was 2060) and every integration
binary ok. The release-only sort perf test did not fail in this run. The live SQL suite was not run:
the card changes no query — the speed search only ranks what the existing `Node::Contents` answers
already loaded.

## Notes and open points

- The frame budget test pins 400 blocks where the search measures 190; it is a per-frame ranking guard,
  not a wall-clock p95. No p95 harness exists in this repo; the AC's "frame p95 within the tree budget"
  is covered by that budget plus the `ranks` counter, not by a timed measurement.
- Revealing a row deep in a 10 000-row list costs ~135 blocks/frame over a list at rest — that is the
  pinned header strips the tree already draws for any deep scroll, not the search; the budget test
  measures against the same scrolled list so it is not counted against the search.
- The tooltip test stands the pointer still for 40 frames because egui's `tooltip_delay` is 0.5 s.
- `SpeedSearch::ranks` remains a test-only counter, documented as such.

KANBAN-DONE Y-61
