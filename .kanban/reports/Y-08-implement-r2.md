# Y-08 implement r2 (rework)

Commit `b54553e` on top of r1 (`6489849`, `d2b562d`, `ddca29b`).

## Findings addressed
- **architecture: markers leak out of the grid**: one owner in `src/model/result.rs`:
  `MATCH_START`, `MATCH_END`, `MATCH_TYPE` (`"match"`), `MatchLine`, `match_lines`, `unmarked(&str)`,
  `without_marks(&ResultSet) -> Cow<ResultSet>` (all `pub(crate)`). Applied where a `match` cell leaves
  the grid:
  - `model::export::export_with`: file export and every grid TSV copy (row, picked rows, block).
  - `model::copy_as::copy_as`: IN-list, INSERT, Markdown, JSON.
  - cell viewer (`src/ui/app/export.rs`) and grid single-cell copy: `unmarked`.
  - Removed the private `without_markers` copies from the grid.
- **architecture: grid coupled to `es::reply`**: the grid now imports only `model::result`. `es::reply`
  and `es::index_query` take the constants from there.
- **architecture / code-guidelines: per-frame parsing**: `match_lines` runs once per drawn row and is
  shared by `matched_columns` and `show_match`. Hover is lazy (`on_hover_ui`).
- **code-guidelines**: dropped the unused `Clone` derive on `MatchLine`. The grid's TSV path no longer
  maps every line through a strip.
- **test-coverage: untested row copy and inert match column**: the grid test now copies the row
  (Ctrl+Shift+C) and checks that no marker is copied. New test `the_match_column_neither_sorts_nor_filters`
  checks that the header click does not sort, the header menu has no Filter, and the cell menu has no
  Filter/Exclude.

## Also changed
- `src/es/reply.rs`: a request that asks for `\u0001`-tagged highlights always gets the `match` column.
  Before, it got the column only when a hit carried a fragment. Verified live: ES makes no fragment for a
  match on a number (`total: 2024` searched as `2024`), so a search matching only numbers or dates lost
  the column. Such a hit now has a NULL match cell.
- New tests:
  - `reply::a_search_asking_for_marks_keeps_the_match_column_without_fragments`
  - `copy_as::copies_and_exports_leave_the_match_markers_out` (every Copy-as kind plus CSV export)
  - `app::tests::export::the_viewer_shows_a_match_cell_without_markers`

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green. Lib: 1546 passed,
  0 failed. The first run had one failure, `ui::app::tests::test_connection::the_button_is_off_while_a_test_runs`
  (Redis counter, outside this card, already flagged in the r1 code-guidelines review). It passed on rerun.
- `ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD=… cargo test --test live_es -- --ignored --test-threads=1`:
  17 passed.

## Open
- A hit that matched only on a number or date field has an empty (NULL) match cell. ES makes no fragment
  for those fields with the prescribed highlight block.
- `without_marks` copies the set once per export or copy when it has a `match` column. ES hit sets are
  ≤ size 1000, so the cost is small.
- `tests/uat` was not run.

KANBAN-DONE Y-08
