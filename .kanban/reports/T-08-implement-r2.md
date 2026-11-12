# T-08 implement r2 — Grid lays out only visible columns

Commits: b7f69a0, ba0df32, 5552fd2, cb3cd5c.

## Changed
- `src/ui/grid.rs`
  - `show_grid` takes `widths: &mut [f32]` (card scope). Per frame: column starts from the widths
    (`column_lefts`), visible range from the horizontal clip rect (`visible_columns`, binary search),
    then `Column::exact` for row number, leading spacer, visible columns, trailing spacer. Spacers
    keep the total width, so the horizontal scroll extent is unchanged.
  - TableBuilder `resizable` dropped; own drag handle per visible header edge (`resize_handle`)
    writes into `widths`, clamped to `MIN_COLUMN_WIDTH`, cursor `ResizeColumn`, edge rule painted.
  - Arrow move scrolls horizontally to the target column computed from the widths (the column may
    not be laid out); `ScrollAnimation::none()`.
  - Tests: `a_dragged_width_survives_scrolling_the_column_out_and_back`,
    `an_arrow_to_a_column_out_of_view_scrolls_it_into_view`; test helper `Drawn` gained `rules`
    (x of the vertical edge rules) to find the drag handle; `settled` draws the two frames a scroll
    takes to land in the test harness.
- `src/ui/app/view.rs` — passes `&mut self.widths[index]` (fallback `flat` vec is mutable).
- `examples/perf_frames.rs` — `&mut widths`; new scenario `grid_wide_hscroll` (100 000 × 200,
  60 frames, 8 ms budget, scrolls right 300 pt/frame, fails unless the first column on screen is past
  `frames`) + test; card table test updated.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green
  (lib 1228 passed, 5 ignored; perf_frames 11 passed; rest green).
- UAT: `cargo test --test uat -- --ignored --test-threads=1` with the local test env — 11 passed.
- Perf (release, `PERF_ONLY=…`):

  | scenario | before p95 | after p95 | budget |
  |---|---|---|---|
  | grid_wide_scroll | 10.5 ms | 2.3 ms | 8 |
  | grid_wide_hscroll | — | 2.1 ms | 8 |

- Mutation check: removing the horizontal `scroll_to_rect` fails both new tests.

## Open
- `.kanban/architecture.md` (~line 881) still lists `widths: &[f32]` for `show_grid`; the card scope
  asks for `&mut [f32]`. No ref holds a `&mut` version (`git log --all -S`). I implemented the card;
  architecture.md is outside my boundaries, so the overseer should update it.

KANBAN-DONE T-08
