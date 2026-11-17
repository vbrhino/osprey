# Y-40 review — test-coverage, round 2

Only commit since r1: dd5981e (value pane reads the row behind the sort order). It adds
`the_pane_reads_the_row_behind_the_order_the_grid_draws_in` and touches `view.rs`.
`src/ui/value_view.rs`, `src/ui/grid.rs`, `src/store/settings.rs` and the other tests in
`src/ui/app/tests/value_pane.rs` are unchanged since r1. The new test is sound and introduces no defect.

## r1 findings still open

1. value_view.rs `a_cell_shown_over_ten_frames_is_read_once` — still builds a >1 MiB document, so the kind is `Text`; the cached JSON tree is not exercised. Unfixed.
2. value_pane.rs `the_pane_starts_at_the_stored_width_and_saves_it_only_when_it_moves` — still never drags; the store is seeded with 500 and read back as 500. Unfixed.
3. `cut` — no multi-byte-straddle test. Unfixed.
4. `cached` / `Entry::holds` — no same-id/different-bytes test. Unfixed.
5. `Copy` button — untested. Unfixed.
6. "no cell picked" state and no pane on non-key tabs — untested. Unfixed.
7. `document` non-documents (`[oops`, `{`, `"x"`, leading whitespace) — untested. Unfixed.
8-11. (range edges, hex line 2/padding, grid compact-JSON width, settings fallback/clamp) — unchanged; low priority.

Findings 1 and 2 are real defects of the facet (tests that do not test their acceptance criterion).

VERDICT: rework

KANBAN-DONE Y-40
