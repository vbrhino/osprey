# T-08 implement r3 — rework of the test-coverage findings

Commit: 89fa1e5 (on top of b7f69a0, ba0df32, 5552fd2, cb3cd5c).

## Changed
- `src/ui/grid.rs` (tests only):
  - Finding 1: `visible_columns_include_the_partly_visible_edges` is a table test of
    `visible_columns(&column_lefts(..), Rangef)`. It covers:
    - inside one column, a column partly visible at both edges, a view on a boundary, a view
      ending where the next column starts, one point of the last column, past the last column,
      and zero columns;
    - `column_lefts` itself, including the minimum width.
    It fails if either `partition_point` predicate is flipped (`<=` ↔ `<`), checked by mutation.
  - Finding 2: `an_arrow_to_a_column_out_of_view_scrolls_it_into_view` now asserts that the edge rule
    right of column 11 is at x ≤ 1200, so the whole column is on screen. A scroll target 30 pt short
    makes it fail (mutation checked).
  - Finding 3: new `a_drag_narrower_than_the_minimum_stops_at_the_minimum`, which drags left by 200
    and expects `widths[0] == MIN_COLUMN_WIDTH`. It fails without the clamp (mutation checked).
    The drag is now a shared helper `drag_first_edge`, also used by the width-kept test.
- No production code changed in this round.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green
  (lib 1230 passed, 5 ignored; perf_frames 11 passed; rest green).
- UAT (r1, production code unchanged since): 11 passed. Perf p95 (r2): `grid_wide_scroll` 2.3 ms,
  `grid_wide_hscroll` 2.1 ms, budget 8 ms.

## Open
- Finding 4 (optional, not done): there is no app-level test that a drag reaches `self.widths[index]`.
- Architecture review: `.kanban/architecture.md` (~line 881) still lists `widths: &[f32]`, while the
  card asks for `&mut [f32]`. The overseer needs to update it.
- Architecture review: in `src/ui/app/view.rs`, a drag while the slot's widths do not yet match the
  set lands in the per-frame `flat` fallback and is lost until the widths are resampled. This is
  transient, and width sampling is outside this card.

KANBAN-DONE T-08
